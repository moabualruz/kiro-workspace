# MinIO Encryption Guide

## Overview

MinIO provides comprehensive encryption capabilities to protect data both at rest and in transit. This guide covers encryption strategies, key management, and implementation patterns for secure object storage.

## Encryption Types

### 1. Encryption at Rest

Protects data stored on disk from unauthorized access.

**Methods**:

- **Server-Side Encryption (SSE)**: MinIO encrypts objects before writing to disk
- **Client-Side Encryption**: Client encrypts data before sending to MinIO

### 2. Encryption in Transit

Protects data during transmission between client and server.

**Methods**:

- **TLS/SSL**: HTTPS connections encrypt all network traffic
- **Certificate-based authentication**: Mutual TLS for enhanced security

## Server-Side Encryption (SSE)

MinIO supports three SSE modes compatible with AWS S3:

### SSE-S3 (Server-Side Encryption with MinIO-Managed Keys)

MinIO manages encryption keys automatically.

**Enable SSE-S3 for Bucket**:

```bash
# Using MinIO Client
mc encrypt set sse-s3 myminio/my-bucket
```

**Upload with SSE-S3 (Kotlin)**:

```kotlin
import software.amazon.awssdk.services.s3.S3Client
import software.amazon.awssdk.services.s3.model.*

fun uploadWithSSES3(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    data: ByteArray
): String {
    val request = PutObjectRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .serverSideEncryption(ServerSideEncryption.AES256)
        .build()
    
    val response = s3Client.putObject(request, RequestBody.fromBytes(data))
    println("Object uploaded with SSE-S3 encryption")
    
    return response.versionId()
}
```

### SSE-C (Server-Side Encryption with Customer-Provided Keys)

Client provides encryption key with each request.

**Upload with SSE-C**:

```kotlin
import java.security.MessageDigest
import java.util.Base64
import javax.crypto.KeyGenerator

fun uploadWithSSEC(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    data: ByteArray,
    encryptionKey: ByteArray
): String {
    // Calculate MD5 of the key
    val md5 = MessageDigest.getInstance("MD5")
    val keyMD5 = Base64.getEncoder().encodeToString(md5.digest(encryptionKey))
    val keyBase64 = Base64.getEncoder().encodeToString(encryptionKey)
    
    val request = PutObjectRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .sseCustomerAlgorithm("AES256")
        .sseCustomerKey(keyBase64)
        .sseCustomerKeyMD5(keyMD5)
        .build()
    
    val response = s3Client.putObject(request, RequestBody.fromBytes(data))
    println("Object uploaded with SSE-C encryption")
    
    return response.versionId()
}

fun downloadWithSSEC(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    encryptionKey: ByteArray
): ByteArray {
    val md5 = MessageDigest.getInstance("MD5")
    val keyMD5 = Base64.getEncoder().encodeToString(md5.digest(encryptionKey))
    val keyBase64 = Base64.getEncoder().encodeToString(encryptionKey)
    
    val request = GetObjectRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .sseCustomerAlgorithm("AES256")
        .sseCustomerKey(keyBase64)
        .sseCustomerKeyMD5(keyMD5)
        .build()
    
    return s3Client.getObjectAsBytes(request).asByteArray()
}

// Generate a secure encryption key
fun generateEncryptionKey(): ByteArray {
    val keyGen = KeyGenerator.getInstance("AES")
    keyGen.init(256) // 256-bit key
    return keyGen.generateKey().encoded
}
```

### SSE-KMS (Server-Side Encryption with Key Management Service)

Uses external KMS for key management (MinIO KMS or compatible services).

**Upload with SSE-KMS**:

```kotlin
fun uploadWithSSEKMS(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    data: ByteArray,
    kmsKeyId: String
): String {
    val request = PutObjectRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .serverSideEncryption(ServerSideEncryption.AWS_KMS)
        .ssekmsKeyId(kmsKeyId)
        .build()
    
    val response = s3Client.putObject(request, RequestBody.fromBytes(data))
    println("Object uploaded with SSE-KMS encryption")
    
    return response.versionId()
}
```

## MinIO Key Management Service (KMS)

MinIO KMS is a high-performance key management system optimized for object storage at scale.

### KMS Architecture

```
┌─────────────┐
│   Client    │
└──────┬──────┘
       │
       ▼
┌─────────────┐      ┌──────────────┐
│   MinIO     │◄────►│  MinIO KMS   │
│   Server    │      │              │
└─────────────┘      └──────┬───────┘
                            │
                            ▼
                     ┌──────────────┐
                     │  Key Store   │
                     │  (Encrypted) │
                     └──────────────┘
```

### KMS Configuration

**MinIO Server Configuration**:

```bash
# Set KMS endpoint
export MINIO_KMS_KES_ENDPOINT=https://kes.example.com:7373
export MINIO_KMS_KES_KEY_NAME=my-master-key
export MINIO_KMS_KES_CERT_FILE=/path/to/client.cert
export MINIO_KMS_KES_KEY_FILE=/path/to/client.key
export MINIO_KMS_KES_CA_PATH=/path/to/ca.cert

# Start MinIO with KMS
minio server /data
```

### Key Hierarchy

MinIO uses a three-tier key hierarchy:

1. **Master Key**: Stored in KMS, never leaves KMS
2. **Data Encryption Key (DEK)**: Generated per object, encrypted by master key
3. **Object Data**: Encrypted with DEK

```
Master Key (KMS)
    │
    ├─► DEK for Object 1 (encrypted)
    │       └─► Object 1 Data (encrypted)
    │
    ├─► DEK for Object 2 (encrypted)
    │       └─► Object 2 Data (encrypted)
    │
    └─► DEK for Object N (encrypted)
            └─► Object N Data (encrypted)
```

### Key Rotation

**Automatic Key Rotation**:

```kotlin
class KeyRotationManager(
    private val s3Client: S3Client,
    private val kmsClient: KMSClient
) {
    
    fun rotateObjectKeys(
        bucketName: String,
        oldKeyId: String,
        newKeyId: String
    ) {
        // List all objects encrypted with old key
        val objects = listObjectsWithKey(bucketName, oldKeyId)
        
        objects.forEach { objectKey ->
            // Re-encrypt object with new key
            reencryptObject(bucketName, objectKey, newKeyId)
        }
        
        println("Rotated ${objects.size} objects to new key")
    }
    
    private fun reencryptObject(
        bucketName: String,
        objectKey: String,
        newKeyId: String
    ) {
        // Copy object to itself with new encryption key
        val copyRequest = CopyObjectRequest.builder()
            .sourceBucket(bucketName)
            .sourceKey(objectKey)
            .destinationBucket(bucketName)
            .destinationKey(objectKey)
            .serverSideEncryption(ServerSideEncryption.AWS_KMS)
            .ssekmsKeyId(newKeyId)
            .metadataDirective(MetadataDirective.COPY)
            .build()
        
        s3Client.copyObject(copyRequest)
    }
    
    private fun listObjectsWithKey(
        bucketName: String,
        keyId: String
    ): List<String> {
        // Implementation would query objects and filter by KMS key ID
        // This is a simplified example
        return emptyList()
    }
}
```

## Encryption in Transit (TLS/SSL)

### Enabling TLS

**Generate Self-Signed Certificate** (for testing):

```bash
# Generate private key
openssl genrsa -out private.key 2048

# Generate certificate
openssl req -new -x509 -days 365 -key private.key -out public.crt \
  -subj "/C=US/ST=State/L=City/O=Organization/CN=minio.example.com"

# Place certificates in MinIO certs directory
mkdir -p ~/.minio/certs
cp private.key ~/.minio/certs/
cp public.crt ~/.minio/certs/
```

**Start MinIO with TLS**:

```bash
minio server --certs-dir ~/.minio/certs /data
```

**Connect with TLS (Kotlin)**:

```kotlin
import software.amazon.awssdk.http.apache.ApacheHttpClient
import javax.net.ssl.SSLContext
import javax.net.ssl.TrustManagerFactory
import java.security.KeyStore
import java.security.cert.CertificateFactory
import java.io.FileInputStream

fun createSecureS3Client(
    endpoint: String,
    accessKey: String,
    secretKey: String,
    caCertPath: String? = null
): S3Client {
    val credentials = AwsBasicCredentials.create(accessKey, secretKey)
    
    val httpClientBuilder = ApacheHttpClient.builder()
    
    // Configure custom SSL context if CA certificate provided
    caCertPath?.let { certPath ->
        val sslContext = createSSLContext(certPath)
        httpClientBuilder.tlsKeyManagersProvider { sslContext.keyManagers }
        httpClientBuilder.tlsTrustManagersProvider { sslContext.trustManagers }
    }
    
    val httpClient = httpClientBuilder.build()
    
    val s3Configuration = S3Configuration.builder()
        .pathStyleAccessEnabled(true)
        .build()
    
    return S3Client.builder()
        .endpointOverride(URI.create(endpoint))
        .credentialsProvider(StaticCredentialsProvider.create(credentials))
        .region(Region.US_EAST_1)
        .serviceConfiguration(s3Configuration)
        .httpClient(httpClient)
        .build()
}

private fun createSSLContext(caCertPath: String): SSLContext {
    val certificateFactory = CertificateFactory.getInstance("X.509")
    val certificate = FileInputStream(caCertPath).use { fis ->
        certificateFactory.generateCertificate(fis)
    }
    
    val keyStore = KeyStore.getInstance(KeyStore.getDefaultType())
    keyStore.load(null, null)
    keyStore.setCertificateEntry("ca", certificate)
    
    val trustManagerFactory = TrustManagerFactory.getInstance(
        TrustManagerFactory.getDefaultAlgorithm()
    )
    trustManagerFactory.init(keyStore)
    
    val sslContext = SSLContext.getInstance("TLS")
    sslContext.init(null, trustManagerFactory.trustManagers, null)
    
    return sslContext
}
```

### Mutual TLS (mTLS)

For enhanced security, require client certificates:

**MinIO Configuration**:

```bash
# Enable client certificate verification
export MINIO_OPTS="--certs-dir ~/.minio/certs"

# Place client CA certificate
cp client-ca.crt ~/.minio/certs/CAs/
```

**Client Configuration with mTLS**:

```kotlin
import javax.net.ssl.KeyManagerFactory
import java.security.KeyStore

fun createMutualTLSClient(
    endpoint: String,
    accessKey: String,
    secretKey: String,
    clientCertPath: String,
    clientKeyPath: String,
    caCertPath: String
): S3Client {
    val credentials = AwsBasicCredentials.create(accessKey, secretKey)
    
    // Load client certificate and key
    val keyStore = loadClientKeyStore(clientCertPath, clientKeyPath)
    
    val keyManagerFactory = KeyManagerFactory.getInstance(
        KeyManagerFactory.getDefaultAlgorithm()
    )
    keyManagerFactory.init(keyStore, "password".toCharArray())
    
    // Load CA certificate
    val trustStore = loadTrustStore(caCertPath)
    val trustManagerFactory = TrustManagerFactory.getInstance(
        TrustManagerFactory.getDefaultAlgorithm()
    )
    trustManagerFactory.init(trustStore)
    
    // Create SSL context with both key and trust managers
    val sslContext = SSLContext.getInstance("TLS")
    sslContext.init(
        keyManagerFactory.keyManagers,
        trustManagerFactory.trustManagers,
        null
    )
    
    val httpClient = ApacheHttpClient.builder()
        .tlsKeyManagersProvider { keyManagerFactory.keyManagers }
        .tlsTrustManagersProvider { trustManagerFactory.trustManagers }
        .build()
    
    val s3Configuration = S3Configuration.builder()
        .pathStyleAccessEnabled(true)
        .build()
    
    return S3Client.builder()
        .endpointOverride(URI.create(endpoint))
        .credentialsProvider(StaticCredentialsProvider.create(credentials))
        .region(Region.US_EAST_1)
        .serviceConfiguration(s3Configuration)
        .httpClient(httpClient)
        .build()
}

private fun loadClientKeyStore(
    certPath: String,
    keyPath: String
): KeyStore {
    // Implementation to load PKCS12 or JKS keystore
    // This is a simplified example
    val keyStore = KeyStore.getInstance("PKCS12")
    FileInputStream(certPath).use { fis ->
        keyStore.load(fis, "password".toCharArray())
    }
    return keyStore
}

private fun loadTrustStore(caCertPath: String): KeyStore {
    val certificateFactory = CertificateFactory.getInstance("X.509")
    val certificate = FileInputStream(caCertPath).use { fis ->
        certificateFactory.generateCertificate(fis)
    }
    
    val trustStore = KeyStore.getInstance(KeyStore.getDefaultType())
    trustStore.load(null, null)
    trustStore.setCertificateEntry("ca", certificate)
    
    return trustStore
}
```

## Client-Side Encryption

Encrypt data before sending to MinIO for maximum security.

### AES Encryption Example

```kotlin
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec
import javax.crypto.spec.SecretKeySpec
import java.security.SecureRandom

class ClientSideEncryption {
    
    companion object {
        private const val ALGORITHM = "AES/GCM/NoPadding"
        private const val TAG_LENGTH_BIT = 128
        private const val IV_LENGTH_BYTE = 12
    }
    
    fun generateKey(): SecretKey {
        val keyGen = KeyGenerator.getInstance("AES")
        keyGen.init(256, SecureRandom())
        return keyGen.generateKey()
    }
    
    fun encrypt(data: ByteArray, key: SecretKey): EncryptedData {
        val cipher = Cipher.getInstance(ALGORITHM)
        
        // Generate random IV
        val iv = ByteArray(IV_LENGTH_BYTE)
        SecureRandom().nextBytes(iv)
        
        val parameterSpec = GCMParameterSpec(TAG_LENGTH_BIT, iv)
        cipher.init(Cipher.ENCRYPT_MODE, key, parameterSpec)
        
        val ciphertext = cipher.doFinal(data)
        
        return EncryptedData(ciphertext, iv)
    }
    
    fun decrypt(encryptedData: EncryptedData, key: SecretKey): ByteArray {
        val cipher = Cipher.getInstance(ALGORITHM)
        val parameterSpec = GCMParameterSpec(TAG_LENGTH_BIT, encryptedData.iv)
        cipher.init(Cipher.DECRYPT_MODE, key, parameterSpec)
        
        return cipher.doFinal(encryptedData.ciphertext)
    }
}

data class EncryptedData(
    val ciphertext: ByteArray,
    val iv: ByteArray
)

// Usage with MinIO
class SecureObjectStorage(
    private val s3Client: S3Client,
    private val encryption: ClientSideEncryption
) {
    
    fun uploadEncrypted(
        bucketName: String,
        objectKey: String,
        data: ByteArray,
        encryptionKey: SecretKey
    ): String {
        // Encrypt data client-side
        val encryptedData = encryption.encrypt(data, encryptionKey)
        
        // Store IV in metadata
        val metadata = mapOf(
            "x-amz-meta-iv" to Base64.getEncoder().encodeToString(encryptedData.iv),
            "x-amz-meta-encrypted" to "true"
        )
        
        val request = PutObjectRequest.builder()
            .bucket(bucketName)
            .key(objectKey)
            .metadata(metadata)
            .build()
        
        val response = s3Client.putObject(
            request,
            RequestBody.fromBytes(encryptedData.ciphertext)
        )
        
        return response.versionId()
    }
    
    fun downloadDecrypted(
        bucketName: String,
        objectKey: String,
        encryptionKey: SecretKey
    ): ByteArray {
        // Download object
        val getRequest = GetObjectRequest.builder()
            .bucket(bucketName)
            .key(objectKey)
            .build()
        
        val response = s3Client.getObject(getRequest)
        val ciphertext = response.readAllBytes()
        
        // Get IV from metadata
        val headRequest = HeadObjectRequest.builder()
            .bucket(bucketName)
            .key(objectKey)
            .build()
        
        val headResponse = s3Client.headObject(headRequest)
        val ivBase64 = headResponse.metadata()["iv"]
            ?: throw IllegalStateException("IV not found in metadata")
        
        val iv = Base64.getDecoder().decode(ivBase64)
        
        // Decrypt data
        val encryptedData = EncryptedData(ciphertext, iv)
        return encryption.decrypt(encryptedData, encryptionKey)
    }
}
```

## Encryption Best Practices

### Key Management

1. **Never hardcode keys**: Use environment variables or key management systems
2. **Rotate keys regularly**: Implement automated key rotation
3. **Use strong keys**: Minimum 256-bit AES keys
4. **Separate key storage**: Store keys separately from encrypted data
5. **Access control**: Restrict key access to authorized users/services

### Encryption Strategy Selection

**Use SSE-S3 when**:

- Simple encryption requirements
- MinIO manages all keys
- No external KMS needed

**Use SSE-C when**:

- Full control over encryption keys required
- Keys managed by application
- No KMS infrastructure available

**Use SSE-KMS when**:

- Enterprise key management required
- Centralized key governance needed
- Audit trail for key usage required
- Key rotation automation needed

**Use Client-Side Encryption when**:

- Maximum security required
- Zero-trust architecture
- Data must be encrypted before leaving client

### Multi-Tenant Encryption

```kotlin
class MultiTenantEncryptionManager(
    private val s3Client: S3Client,
    private val kmsClient: KMSClient
) {
    
    // Each tenant gets their own KMS key
    private val tenantKeys = mutableMapOf<String, String>()
    
    fun createTenantKey(tenantId: String): String {
        // Create dedicated KMS key for tenant
        val keyId = kmsClient.createKey(
            alias = "tenant-$tenantId",
            description = "Encryption key for tenant $tenantId"
        )
        
        tenantKeys[tenantId] = keyId
        return keyId
    }
    
    fun uploadTenantObject(
        tenantId: String,
        bucketName: String,
        objectKey: String,
        data: ByteArray
    ): String {
        val keyId = tenantKeys[tenantId]
            ?: throw IllegalStateException("No key found for tenant: $tenantId")
        
        val request = PutObjectRequest.builder()
            .bucket(bucketName)
            .key(objectKey)
            .serverSideEncryption(ServerSideEncryption.AWS_KMS)
            .ssekmsKeyId(keyId)
            .metadata(mapOf("tenant-id" to tenantId))
            .build()
        
        val response = s3Client.putObject(request, RequestBody.fromBytes(data))
        return response.versionId()
    }
    
    fun revokeTenantAccess(tenantId: String) {
        val keyId = tenantKeys[tenantId] ?: return
        
        // Disable the KMS key to prevent decryption
        kmsClient.disableKey(keyId)
        
        println("Tenant $tenantId access revoked")
    }
}

// Mock KMS client interface
interface KMSClient {
    fun createKey(alias: String, description: String): String
    fun disableKey(keyId: String)
}
```

### Compliance Considerations

**HIPAA Compliance**:

```kotlin
class HIPAACompliantStorage(private val s3Client: S3Client) {
    
    fun storePatientData(
        patientId: String,
        data: ByteArray,
        kmsKeyId: String
    ): String {
        val objectKey = "patients/$patientId/${System.currentTimeMillis()}"
        
        val request = PutObjectRequest.builder()
            .bucket("hipaa-compliant-bucket")
            .key(objectKey)
            // Encryption at rest (required for HIPAA)
            .serverSideEncryption(ServerSideEncryption.AWS_KMS)
            .ssekmsKeyId(kmsKeyId)
            // Metadata for audit trail
            .metadata(mapOf(
                "patient-id" to patientId,
                "phi" to "true",
                "encrypted" to "true",
                "compliance" to "HIPAA"
            ))
            .build()
        
        val response = s3Client.putObject(request, RequestBody.fromBytes(data))
        
        // Log access for audit trail
        logAccess("UPLOAD", patientId, objectKey, response.versionId())
        
        return response.versionId()
    }
    
    private fun logAccess(
        operation: String,
        patientId: String,
        objectKey: String,
        versionId: String
    ) {
        // Implementation would log to audit system
        println("AUDIT: $operation - Patient: $patientId, Object: $objectKey, Version: $versionId")
    }
}
```

## Performance Considerations

### Encryption Overhead

- **SSE-S3/SSE-KMS**: Minimal overhead (~1-2%)
- **SSE-C**: Slightly higher due to key transmission
- **Client-Side**: Highest overhead (5-10%), but maximum security

### Optimization Tips

1. **Use hardware acceleration**: Enable AES-NI on CPUs
2. **Batch operations**: Encrypt multiple objects in parallel
3. **Appropriate algorithms**: Use AES-GCM for best performance
4. **Connection pooling**: Reuse TLS connections
5. **Compression before encryption**: Reduce data size first

## Troubleshooting

### Common Issues

**Issue**: "Access Denied" when accessing encrypted object
**Solution**: Ensure KMS key permissions are correctly configured

**Issue**: TLS handshake failures
**Solution**: Verify certificate validity and trust chain

**Issue**: Performance degradation with encryption
**Solution**: Enable hardware acceleration and use connection pooling

## References

- [MinIO Encryption Documentation](https://min.io/docs/minio/linux/operations/server-side-encryption.html)
- [MinIO KMS Documentation](https://min.io/docs/kes/index.html)
- [AWS S3 Encryption](https://docs.aws.amazon.com/AmazonS3/latest/userguide/UsingEncryption.html)
- [NIST Encryption Standards](https://csrc.nist.gov/projects/cryptographic-standards-and-guidelines)
