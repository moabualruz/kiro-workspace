# MinIO Healthcare Compliance (HIPAA & GDPR)

## Overview

This guide covers MinIO configuration and best practices for healthcare compliance, focusing on HIPAA (Health Insurance Portability and Accountability Act) and GDPR (General Data Protection Regulation) requirements.

## HIPAA Compliance

### HIPAA Requirements for Object Storage

**Technical Safeguards (§164.312)**:

1. **Access Control**: Unique user identification, emergency access, automatic logoff, encryption
2. **Audit Controls**: Hardware, software, and procedural mechanisms to record and examine activity
3. **Integrity**: Mechanisms to ensure PHI is not improperly altered or destroyed
4. **Transmission Security**: Encryption of PHI during transmission

**Physical Safeguards (§164.310)**:

1. **Facility Access Controls**: Procedures to limit physical access
2. **Workstation Security**: Policies for workstation use
3. **Device and Media Controls**: Policies for hardware and electronic media

### MinIO HIPAA Configuration

**1. Encryption at Rest**:

```bash
# Enable server-side encryption with KMS
export MINIO_KMS_KES_ENDPOINT=https://kes.example.com:7373
export MINIO_KMS_KES_KEY_NAME=hipaa-master-key
export MINIO_KMS_KES_CERT_FILE=/path/to/client.cert
export MINIO_KMS_KES_KEY_FILE=/path/to/client.key

# Start MinIO
minio server /data
```

**2. Encryption in Transit**:

```bash
# Generate TLS certificates
openssl req -new -x509 -days 365 -key private.key -out public.crt

# Place in MinIO certs directory
mkdir -p ~/.minio/certs
cp private.key ~/.minio/certs/
cp public.crt ~/.minio/certs/

# MinIO automatically enables TLS
minio server /data
```

**3. Access Control**:

```bash
# Create HIPAA-compliant IAM policy
cat > hipaa-policy.json <<EOF
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Effect": "Allow",
      "Action": [
        "s3:GetObject",
        "s3:PutObject"
      ],
      "Resource": ["arn:aws:s3:::hipaa-bucket/*"],
      "Condition": {
        "StringEquals": {
          "s3:x-amz-server-side-encryption": "aws:kms"
        }
      }
    }
  ]
}
EOF

mc admin policy create myminio hipaa-policy hipaa-policy.json
```

**4. Audit Logging**:

```bash
# Enable audit logging to Kafka
export MINIO_AUDIT_KAFKA_ENABLE_target1="on"
export MINIO_AUDIT_KAFKA_BROKERS_target1="kafka1:9092"
export MINIO_AUDIT_KAFKA_TOPIC_target1="hipaa-audit-logs"

# Start MinIO
minio server /data
```

**5. Object Locking (Data Integrity)**:

```bash
# Create bucket with object locking
mc mb --with-lock myminio/hipaa-records

# Set 6-year retention (HIPAA requirement)
mc retention set --default COMPLIANCE "6y" myminio/hipaa-records
```

### HIPAA-Compliant Storage Implementation

```kotlin
import software.amazon.awssdk.services.s3.S3Client
import software.amazon.awssdk.services.s3.model.*
import java.time.Instant
import java.time.temporal.ChronoUnit

class HIPAACompliantStorage(
    private val s3Client: S3Client,
    private val kmsKeyId: String,
    private val auditLogger: AuditLogger
) {
    
    companion object {
        private const val HIPAA_BUCKET = "hipaa-records"
        private const val RETENTION_YEARS = 6L
    }
    
    fun initializeBucket() {
        // Create bucket with object locking
        val createRequest = CreateBucketRequest.builder()
            .bucket(HIPAA_BUCKET)
            .objectLockEnabledForBucket(true)
            .build()
        
        s3Client.createBucket(createRequest)
        
        // Set default retention
        setDefaultRetention(
            s3Client,
            HIPAA_BUCKET,
            days = (RETENTION_YEARS * 365).toInt(),
            mode = ObjectLockRetentionMode.COMPLIANCE
        )
        
        // Enable versioning (required for object locking)
        enableVersioning(s3Client, HIPAA_BUCKET)
        
        // Set bucket encryption
        setBucketEncryption(s3Client, HIPAA_BUCKET, kmsKeyId)
        
        auditLogger.log("BUCKET_INITIALIZED", HIPAA_BUCKET, "HIPAA-compliant bucket created")
    }
    
    fun storeProtectedHealthInformation(
        patientId: String,
        recordType: String,
        data: ByteArray,
        metadata: Map<String, String>
    ): PHIStorageResult {
        val objectKey = generateObjectKey(patientId, recordType)
        
        // Validate encryption is enabled
        if (!isEncryptionEnabled()) {
            throw SecurityException("Encryption must be enabled for PHI storage")
        }
        
        // Enrich metadata with HIPAA tags
        val enrichedMetadata = metadata + mapOf(
            "patient-id" to patientId,
            "record-type" to recordType,
            "phi" to "true",
            "compliance" to "HIPAA",
            "created-at" to Instant.now().toString()
        )
        
        // Store with encryption
        val request = PutObjectRequest.builder()
            .bucket(HIPAA_BUCKET)
            .key(objectKey)
            .metadata(enrichedMetadata)
            .serverSideEncryption(ServerSideEncryption.AWS_KMS)
            .ssekmsKeyId(kmsKeyId)
            .build()
        
        val response = s3Client.putObject(request, RequestBody.fromBytes(data))
        
        // Audit log
        auditLogger.log(
            action = "STORE_PHI",
            resource = objectKey,
            details = "Patient: $patientId, Type: $recordType, Version: ${response.versionId()}"
        )
        
        return PHIStorageResult(
            objectKey = objectKey,
            versionId = response.versionId(),
            encrypted = true,
            retentionUntil = Instant.now().plus(RETENTION_YEARS * 365, ChronoUnit.DAYS)
        )
    }
    
    fun retrieveProtectedHealthInformation(
        patientId: String,
        objectKey: String,
        requesterId: String,
        purpose: String
    ): ByteArray {
        // Verify access authorization
        if (!isAuthorized(requesterId, patientId, purpose)) {
            auditLogger.log(
                action = "ACCESS_DENIED",
                resource = objectKey,
                details = "Requester: $requesterId, Patient: $patientId, Purpose: $purpose"
            )
            throw SecurityException("Access denied: Insufficient permissions")
        }
        
        // Retrieve object
        val request = GetObjectRequest.builder()
            .bucket(HIPAA_BUCKET)
            .key(objectKey)
            .build()
        
        val data = s3Client.getObjectAsBytes(request).asByteArray()
        
        // Audit log
        auditLogger.log(
            action = "RETRIEVE_PHI",
            resource = objectKey,
            details = "Requester: $requesterId, Patient: $patientId, Purpose: $purpose"
        )
        
        return data
    }
    
    fun deleteProtectedHealthInformation(
        patientId: String,
        objectKey: String,
        requesterId: String,
        reason: String
    ) {
        // HIPAA requires audit trail for deletions
        auditLogger.log(
            action = "DELETE_PHI_REQUESTED",
            resource = objectKey,
            details = "Requester: $requesterId, Patient: $patientId, Reason: $reason"
        )
        
        // Check if object is under retention
        val retention = getObjectRetention(s3Client, HIPAA_BUCKET, objectKey)
        if (retention != null && retention.retainUntilDate.isAfter(Instant.now())) {
            throw IllegalStateException("Cannot delete: Object under retention until ${retention.retainUntilDate}")
        }
        
        // Delete object (creates delete marker in versioned bucket)
        val request = DeleteObjectRequest.builder()
            .bucket(HIPAA_BUCKET)
            .key(objectKey)
            .build()
        
        s3Client.deleteObject(request)
        
        auditLogger.log(
            action = "DELETE_PHI_COMPLETED",
            resource = objectKey,
            details = "Requester: $requesterId, Patient: $patientId"
        )
    }
    
    fun handleDataBreach(patientIds: List<String>) {
        // Place legal hold on all affected patient records
        patientIds.forEach { patientId ->
            val prefix = "patients/$patientId/"
            val objects = listObjectsWithPrefix(HIPAA_BUCKET, prefix)
            
            objects.forEach { objectKey ->
                val versions = listObjectVersions(HIPAA_BUCKET, objectKey)
                versions.forEach { version ->
                    setLegalHold(
                        s3Client,
                        HIPAA_BUCKET,
                        objectKey,
                        version.versionId,
                        enabled = true
                    )
                }
            }
            
            auditLogger.log(
                action = "BREACH_HOLD_APPLIED",
                resource = "patient-$patientId",
                details = "Legal hold applied to all records"
            )
        }
    }
    
    private fun generateObjectKey(patientId: String, recordType: String): String {
        return "patients/$patientId/$recordType/${System.currentTimeMillis()}"
    }
    
    private fun isEncryptionEnabled(): Boolean {
        // Check if KMS key is configured
        return kmsKeyId.isNotEmpty()
    }
    
    private fun isAuthorized(
        requesterId: String,
        patientId: String,
        purpose: String
    ): Boolean {
        // Implementation would check authorization rules
        // - Verify requester has role (doctor, nurse, admin)
        // - Verify requester has access to patient
        // - Verify purpose is legitimate (treatment, payment, operations)
        return true
    }
    
    private fun listObjectsWithPrefix(bucketName: String, prefix: String): List<String> {
        val request = ListObjectsV2Request.builder()
            .bucket(bucketName)
            .prefix(prefix)
            .build()
        
        val response = s3Client.listObjectsV2(request)
        return response.contents().map { it.key() }
    }
    
    private fun listObjectVersions(
        bucketName: String,
        objectKey: String
    ): List<ObjectVersionInfo> {
        // Implementation from previous examples
        return emptyList()
    }
}

data class PHIStorageResult(
    val objectKey: String,
    val versionId: String,
    val encrypted: Boolean,
    val retentionUntil: Instant
)

interface AuditLogger {
    fun log(action: String, resource: String, details: String)
}

data class ObjectVersionInfo(
    val key: String,
    val versionId: String
)
```

### HIPAA Audit Requirements

```kotlin
class HIPAAuditLogger : AuditLogger {
    
    private val auditBucket = "hipaa-audit-logs"
    
    override fun log(action: String, resource: String, details: String) {
        val auditEntry = AuditEntry(
            timestamp = Instant.now(),
            action = action,
            resource = resource,
            details = details,
            userId = getCurrentUserId(),
            ipAddress = getCurrentIPAddress(),
            sessionId = getCurrentSessionId()
        )
        
        // Store audit log
        storeAuditLog(auditEntry)
        
        // Send to SIEM
        sendToSIEM(auditEntry)
        
        // Alert on sensitive operations
        if (isSensitiveOperation(action)) {
            alertSecurityTeam(auditEntry)
        }
    }
    
    private fun storeAuditLog(entry: AuditEntry) {
        // Store in tamper-proof storage
        // Use object locking to prevent modification
    }
    
    private fun sendToSIEM(entry: AuditEntry) {
        // Send to Security Information and Event Management system
    }
    
    private fun isSensitiveOperation(action: String): Boolean {
        return action in listOf(
            "DELETE_PHI_REQUESTED",
            "ACCESS_DENIED",
            "BREACH_HOLD_APPLIED",
            "UNAUTHORIZED_ACCESS_ATTEMPT"
        )
    }
    
    private fun alertSecurityTeam(entry: AuditEntry) {
        // Send alert to security team
    }
    
    private fun getCurrentUserId(): String = "current-user-id"
    private fun getCurrentIPAddress(): String = "192.168.1.100"
    private fun getCurrentSessionId(): String = "session-id"
}

data class AuditEntry(
    val timestamp: Instant,
    val action: String,
    val resource: String,
    val details: String,
    val userId: String,
    val ipAddress: String,
    val sessionId: String
)
```

## GDPR Compliance

### GDPR Requirements for Object Storage

**Key Principles**:

1. **Lawfulness, Fairness, Transparency**: Clear consent and purpose
2. **Purpose Limitation**: Data used only for specified purposes
3. **Data Minimization**: Only necessary data collected
4. **Accuracy**: Data kept accurate and up-to-date
5. **Storage Limitation**: Data retained only as long as necessary
6. **Integrity and Confidentiality**: Appropriate security measures
7. **Accountability**: Demonstrate compliance

**Data Subject Rights**:

1. **Right to Access**: Provide copy of personal data
2. **Right to Rectification**: Correct inaccurate data
3. **Right to Erasure** ("Right to be Forgotten"): Delete personal data
4. **Right to Restriction**: Limit processing
5. **Right to Data Portability**: Provide data in machine-readable format
6. **Right to Object**: Object to processing

### GDPR-Compliant Storage Implementation

```kotlin
class GDPRCompliantStorage(
    private val s3Client: S3Client,
    private val kmsKeyId: String,
    private val auditLogger: AuditLogger
) {
    
    companion object {
        private const val GDPR_BUCKET = "gdpr-personal-data"
    }
    
    fun storePersonalData(
        dataSubjectId: String,
        dataType: String,
        data: ByteArray,
        legalBasis: String,
        purpose: String,
        retentionPeriod: Int
    ): String {
        val objectKey = "subjects/$dataSubjectId/$dataType/${System.currentTimeMillis()}"
        
        val metadata = mapOf(
            "data-subject-id" to dataSubjectId,
            "data-type" to dataType,
            "legal-basis" to legalBasis,
            "purpose" to purpose,
            "retention-days" to retentionPeriod.toString(),
            "created-at" to Instant.now().toString(),
            "gdpr-compliant" to "true"
        )
        
        val request = PutObjectRequest.builder()
            .bucket(GDPR_BUCKET)
            .key(objectKey)
            .metadata(metadata)
            .serverSideEncryption(ServerSideEncryption.AWS_KMS)
            .ssekmsKeyId(kmsKeyId)
            .build()
        
        val response = s3Client.putObject(request, RequestBody.fromBytes(data))
        
        // Set lifecycle policy for automatic deletion
        setObjectExpiration(objectKey, retentionPeriod)
        
        auditLogger.log(
            action = "STORE_PERSONAL_DATA",
            resource = objectKey,
            details = "Subject: $dataSubjectId, Type: $dataType, Legal Basis: $legalBasis"
        )
        
        return response.versionId()
    }
    
    fun handleAccessRequest(dataSubjectId: String): DataSubjectAccessReport {
        // Right to Access: Provide all personal data
        val prefix = "subjects/$dataSubjectId/"
        val objects = listObjectsWithPrefix(GDPR_BUCKET, prefix)
        
        val personalData = objects.map { objectKey ->
            val metadata = getObjectMetadata(GDPR_BUCKET, objectKey)
            val data = downloadObject(GDPR_BUCKET, objectKey)
            
            PersonalDataRecord(
                dataType = metadata["data-type"] ?: "unknown",
                purpose = metadata["purpose"] ?: "unknown",
                legalBasis = metadata["legal-basis"] ?: "unknown",
                createdAt = metadata["created-at"] ?: "unknown",
                data = data
            )
        }
        
        auditLogger.log(
            action = "ACCESS_REQUEST_FULFILLED",
            resource = "subject-$dataSubjectId",
            details = "Provided ${personalData.size} records"
        )
        
        return DataSubjectAccessReport(
            dataSubjectId = dataSubjectId,
            requestDate = Instant.now(),
            records = personalData
        )
    }
    
    fun handleErasureRequest(dataSubjectId: String, reason: String) {
        // Right to Erasure ("Right to be Forgotten")
        val prefix = "subjects/$dataSubjectId/"
        val objects = listObjectsWithPrefix(GDPR_BUCKET, prefix)
        
        objects.forEach { objectKey ->
            // Check if there's a legal obligation to retain
            val metadata = getObjectMetadata(GDPR_BUCKET, objectKey)
            val legalBasis = metadata["legal-basis"]
            
            if (canErase(legalBasis)) {
                // Delete all versions
                val versions = listObjectVersions(GDPR_BUCKET, objectKey)
                versions.forEach { version ->
                    deleteObjectVersion(
                        s3Client,
                        GDPR_BUCKET,
                        objectKey,
                        version.versionId
                    )
                }
                
                auditLogger.log(
                    action = "ERASURE_REQUEST_FULFILLED",
                    resource = objectKey,
                    details = "Subject: $dataSubjectId, Reason: $reason"
                )
            } else {
                auditLogger.log(
                    action = "ERASURE_REQUEST_DENIED",
                    resource = objectKey,
                    details = "Subject: $dataSubjectId, Reason: Legal obligation to retain"
                )
            }
        }
    }
    
    fun handlePortabilityRequest(dataSubjectId: String): ByteArray {
        // Right to Data Portability: Provide data in machine-readable format
        val report = handleAccessRequest(dataSubjectId)
        
        // Convert to JSON
        val json = Json.encodeToString(report)
        
        auditLogger.log(
            action = "PORTABILITY_REQUEST_FULFILLED",
            resource = "subject-$dataSubjectId",
            details = "Provided data in JSON format"
        )
        
        return json.toByteArray()
    }
    
    fun handleRectificationRequest(
        dataSubjectId: String,
        dataType: String,
        correctedData: ByteArray
    ) {
        // Right to Rectification: Update inaccurate data
        val objectKey = findLatestObject(dataSubjectId, dataType)
        
        if (objectKey != null) {
            // Store corrected version
            val metadata = getObjectMetadata(GDPR_BUCKET, objectKey)
            
            val request = PutObjectRequest.builder()
                .bucket(GDPR_BUCKET)
                .key(objectKey)
                .metadata(metadata + mapOf("rectified" to "true"))
                .serverSideEncryption(ServerSideEncryption.AWS_KMS)
                .ssekmsKeyId(kmsKeyId)
                .build()
            
            s3Client.putObject(request, RequestBody.fromBytes(correctedData))
            
            auditLogger.log(
                action = "RECTIFICATION_REQUEST_FULFILLED",
                resource = objectKey,
                details = "Subject: $dataSubjectId, Type: $dataType"
            )
        }
    }
    
    private fun canErase(legalBasis: String?): Boolean {
        // Check if there's a legal obligation to retain
        return legalBasis !in listOf("legal_obligation", "public_interest")
    }
    
    private fun setObjectExpiration(objectKey: String, retentionDays: Int) {
        // Set lifecycle policy for automatic deletion
    }
    
    private fun findLatestObject(dataSubjectId: String, dataType: String): String? {
        val prefix = "subjects/$dataSubjectId/$dataType/"
        val objects = listObjectsWithPrefix(GDPR_BUCKET, prefix)
        return objects.maxByOrNull { it }
    }
    
    private fun getObjectMetadata(bucketName: String, objectKey: String): Map<String, String> {
        val request = HeadObjectRequest.builder()
            .bucket(bucketName)
            .key(objectKey)
            .build()
        
        val response = s3Client.headObject(request)
        return response.metadata()
    }
    
    private fun downloadObject(bucketName: String, objectKey: String): ByteArray {
        val request = GetObjectRequest.builder()
            .bucket(bucketName)
            .key(objectKey)
            .build()
        
        return s3Client.getObjectAsBytes(request).asByteArray()
    }
    
    private fun listObjectsWithPrefix(bucketName: String, prefix: String): List<String> {
        val request = ListObjectsV2Request.builder()
            .bucket(bucketName)
            .prefix(prefix)
            .build()
        
        val response = s3Client.listObjectsV2(request)
        return response.contents().map { it.key() }
    }
    
    private fun listObjectVersions(
        bucketName: String,
        objectKey: String
    ): List<ObjectVersionInfo> {
        // Implementation from previous examples
        return emptyList()
    }
}

data class DataSubjectAccessReport(
    val dataSubjectId: String,
    val requestDate: Instant,
    val records: List<PersonalDataRecord>
)

data class PersonalDataRecord(
    val dataType: String,
    val purpose: String,
    val legalBasis: String,
    val createdAt: String,
    val data: ByteArray
)
```

## Best Practices

### HIPAA Best Practices

1. **Encryption**: Always encrypt PHI at rest and in transit
2. **Access Control**: Implement role-based access control
3. **Audit Logging**: Log all access to PHI
4. **Retention**: Enforce 6-year retention minimum
5. **Breach Response**: Have incident response plan
6. **Business Associate Agreements**: Ensure BAAs with vendors
7. **Regular Audits**: Conduct periodic compliance audits

### GDPR Best Practices

1. **Data Minimization**: Collect only necessary data
2. **Purpose Limitation**: Use data only for stated purposes
3. **Consent Management**: Track and manage consent
4. **Data Subject Rights**: Implement processes for all rights
5. **Data Protection Impact Assessment**: Conduct DPIAs
6. **Privacy by Design**: Build privacy into systems
7. **Data Breach Notification**: 72-hour notification requirement

## References

- [HIPAA Security Rule](https://www.hhs.gov/hipaa/for-professionals/security/index.html)
- [GDPR Official Text](https://gdpr-info.eu/)
- [MinIO Security Documentation](https://min.io/docs/minio/linux/operations/security.html)
- [NIST Cybersecurity Framework](https://www.nist.gov/cyberframework)
