# MinIO Fundamentals

## Overview

MinIO is a high-performance, S3-compatible object storage system designed for cloud-native applications, AI/ML workloads, and large-scale data infrastructure. It provides enterprise-grade features including encryption, versioning, object locking, and lifecycle management while maintaining full compatibility with the Amazon S3 API.

## Key Features

- **S3 API Compatibility**: Full compatibility with Amazon S3 API v4
- **High Performance**: Optimized for throughput and low latency
- **Kubernetes Native**: Designed for containerized deployments
- **Erasure Coding**: Built-in data redundancy and protection
- **Multi-Tenancy**: Support for isolated tenant environments
- **Encryption**: Server-side and client-side encryption support
- **Object Locking**: WORM (Write-Once-Read-Many) compliance
- **Lifecycle Management**: Automated data tiering and expiration

## S3 API Compatibility

MinIO implements the Amazon S3 API, making it a drop-in replacement for S3-compatible applications.

### Supported Operations

**Bucket Operations**:

- `CreateBucket` / `DeleteBucket`
- `ListBuckets`
- `HeadBucket`
- `GetBucketLocation`
- `GetBucketVersioning` / `PutBucketVersioning`
- `GetBucketPolicy` / `PutBucketPolicy` / `DeleteBucketPolicy`
- `GetBucketLifecycle` / `PutBucketLifecycle` / `DeleteBucketLifecycle`
- `GetBucketEncryption` / `PutBucketEncryption` / `DeleteBucketEncryption`
- `GetBucketTagging` / `PutBucketTagging` / `DeleteBucketTagging`

**Object Operations**:

- `PutObject` / `GetObject` / `DeleteObject`
- `HeadObject`
- `CopyObject`
- `ListObjects` / `ListObjectsV2`
- `GetObjectTagging` / `PutObjectTagging` / `DeleteObjectTagging`
- `GetObjectRetention` / `PutObjectRetention`
- `GetObjectLegalHold` / `PutObjectLegalHold`

**Multipart Upload**:

- `CreateMultipartUpload`
- `UploadPart` / `UploadPartCopy`
- `CompleteMultipartUpload`
- `AbortMultipartUpload`
- `ListMultipartUploads`
- `ListParts`

**Advanced Features**:

- `SelectObjectContent` (S3 Select for querying data)
- Presigned URLs for temporary access
- Byte-range requests for partial object retrieval

## Architecture Concepts

### Buckets

Buckets are containers for storing objects. Each bucket:

- Has a globally unique name within the MinIO deployment
- Can contain unlimited objects
- Supports versioning, encryption, and lifecycle policies
- Has configurable access policies

**Bucket Naming Rules**:

- 3-63 characters long
- Lowercase letters, numbers, hyphens, and periods
- Must start and end with a letter or number
- Cannot contain consecutive periods or hyphens

### Objects

Objects are the fundamental entities stored in MinIO:

- Consist of data (file content) and metadata (key-value pairs)
- Identified by a unique key within a bucket
- Can be up to 5TB in size
- Support custom metadata and tags

**Object Key Structure**:

```
bucket-name/path/to/object/filename.ext
```

### Metadata

MinIO supports two types of metadata:

**System Metadata** (automatically managed):

- `Content-Type`
- `Content-Length`
- `Last-Modified`
- `ETag`
- `x-amz-version-id` (when versioning is enabled)

**User Metadata** (custom key-value pairs):

- Prefixed with `x-amz-meta-`
- Example: `x-amz-meta-tenant-id: tenant-123`

## Bucket Operations

### Creating a Bucket

Using MinIO Client (mc):

```bash
mc mb myminio/my-bucket
```

Using AWS SDK (Kotlin):

```kotlin
import software.amazon.awssdk.services.s3.S3Client
import software.amazon.awssdk.services.s3.model.CreateBucketRequest

fun createBucket(s3Client: S3Client, bucketName: String) {
    val request = CreateBucketRequest.builder()
        .bucket(bucketName)
        .build()
    
    s3Client.createBucket(request)
    println("Bucket created: $bucketName")
}
```

### Listing Buckets

```kotlin
import software.amazon.awssdk.services.s3.model.ListBucketsRequest

fun listBuckets(s3Client: S3Client): List<String> {
    val request = ListBucketsRequest.builder().build()
    val response = s3Client.listBuckets(request)
    
    return response.buckets().map { it.name() }
}
```

### Deleting a Bucket

```kotlin
import software.amazon.awssdk.services.s3.model.DeleteBucketRequest

fun deleteBucket(s3Client: S3Client, bucketName: String) {
    // Bucket must be empty before deletion
    val request = DeleteBucketRequest.builder()
        .bucket(bucketName)
        .build()
    
    s3Client.deleteBucket(request)
    println("Bucket deleted: $bucketName")
}
```

## Object Operations

### Uploading Objects

**Simple Upload** (for objects < 5GB):

```kotlin
import software.amazon.awssdk.core.sync.RequestBody
import software.amazon.awssdk.services.s3.model.PutObjectRequest
import java.nio.file.Paths

fun uploadObject(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    filePath: String
) {
    val request = PutObjectRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .contentType("application/octet-stream")
        .metadata(mapOf(
            "tenant-id" to "tenant-123",
            "uploaded-by" to "user-456"
        ))
        .build()
    
    s3Client.putObject(request, RequestBody.fromFile(Paths.get(filePath)))
    println("Object uploaded: $objectKey")
}
```

**Upload with Custom Metadata**:

```kotlin
fun uploadWithMetadata(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    data: ByteArray,
    metadata: Map<String, String>
) {
    val request = PutObjectRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .metadata(metadata)
        .build()
    
    s3Client.putObject(request, RequestBody.fromBytes(data))
}
```

### Downloading Objects

```kotlin
import software.amazon.awssdk.services.s3.model.GetObjectRequest
import java.nio.file.Paths

fun downloadObject(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    downloadPath: String
) {
    val request = GetObjectRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .build()
    
    s3Client.getObject(request, Paths.get(downloadPath))
    println("Object downloaded: $objectKey")
}
```

**Download with Byte Range**:

```kotlin
fun downloadPartialObject(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    startByte: Long,
    endByte: Long
): ByteArray {
    val request = GetObjectRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .range("bytes=$startByte-$endByte")
        .build()
    
    return s3Client.getObjectAsBytes(request).asByteArray()
}
```

### Listing Objects

```kotlin
import software.amazon.awssdk.services.s3.model.ListObjectsV2Request

fun listObjects(
    s3Client: S3Client,
    bucketName: String,
    prefix: String? = null
): List<String> {
    val requestBuilder = ListObjectsV2Request.builder()
        .bucket(bucketName)
        .maxKeys(1000)
    
    prefix?.let { requestBuilder.prefix(it) }
    
    val response = s3Client.listObjectsV2(requestBuilder.build())
    return response.contents().map { it.key() }
}
```

**Paginated Listing**:

```kotlin
fun listAllObjects(
    s3Client: S3Client,
    bucketName: String,
    prefix: String? = null
): List<String> {
    val allKeys = mutableListOf<String>()
    var continuationToken: String? = null
    
    do {
        val requestBuilder = ListObjectsV2Request.builder()
            .bucket(bucketName)
            .maxKeys(1000)
        
        prefix?.let { requestBuilder.prefix(it) }
        continuationToken?.let { requestBuilder.continuationToken(it) }
        
        val response = s3Client.listObjectsV2(requestBuilder.build())
        allKeys.addAll(response.contents().map { it.key() })
        
        continuationToken = if (response.isTruncated) {
            response.nextContinuationToken()
        } else {
            null
        }
    } while (continuationToken != null)
    
    return allKeys
}
```

### Deleting Objects

**Single Object**:

```kotlin
import software.amazon.awssdk.services.s3.model.DeleteObjectRequest

fun deleteObject(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String
) {
    val request = DeleteObjectRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .build()
    
    s3Client.deleteObject(request)
    println("Object deleted: $objectKey")
}
```

**Multiple Objects**:

```kotlin
import software.amazon.awssdk.services.s3.model.Delete
import software.amazon.awssdk.services.s3.model.DeleteObjectsRequest
import software.amazon.awssdk.services.s3.model.ObjectIdentifier

fun deleteObjects(
    s3Client: S3Client,
    bucketName: String,
    objectKeys: List<String>
) {
    val objectsToDelete = objectKeys.map { key ->
        ObjectIdentifier.builder().key(key).build()
    }
    
    val delete = Delete.builder()
        .objects(objectsToDelete)
        .build()
    
    val request = DeleteObjectsRequest.builder()
        .bucket(bucketName)
        .delete(delete)
        .build()
    
    val response = s3Client.deleteObjects(request)
    println("Deleted ${response.deleted().size} objects")
}
```

## Multipart Upload

Multipart upload is recommended for objects larger than 100MB and required for objects larger than 5GB.

### Benefits

- **Improved throughput**: Upload parts in parallel
- **Quick recovery**: Resume failed uploads
- **Pause and resume**: Stop and restart uploads
- **Upload before knowing size**: Begin upload before knowing final object size

### Multipart Upload Process

```kotlin
import software.amazon.awssdk.core.sync.RequestBody
import software.amazon.awssdk.services.s3.model.*
import java.io.File
import java.io.RandomAccessFile

fun multipartUpload(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    filePath: String,
    partSize: Long = 5 * 1024 * 1024 // 5MB parts
) {
    val file = File(filePath)
    val fileSize = file.length()
    
    // Step 1: Initiate multipart upload
    val initiateRequest = CreateMultipartUploadRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .build()
    
    val initiateResponse = s3Client.createMultipartUpload(initiateRequest)
    val uploadId = initiateResponse.uploadId()
    
    try {
        // Step 2: Upload parts
        val completedParts = mutableListOf<CompletedPart>()
        var partNumber = 1
        var position = 0L
        
        RandomAccessFile(file, "r").use { raf ->
            while (position < fileSize) {
                val currentPartSize = minOf(partSize, fileSize - position)
                val buffer = ByteArray(currentPartSize.toInt())
                raf.seek(position)
                raf.readFully(buffer)
                
                val uploadPartRequest = UploadPartRequest.builder()
                    .bucket(bucketName)
                    .key(objectKey)
                    .uploadId(uploadId)
                    .partNumber(partNumber)
                    .build()
                
                val uploadPartResponse = s3Client.uploadPart(
                    uploadPartRequest,
                    RequestBody.fromBytes(buffer)
                )
                
                completedParts.add(
                    CompletedPart.builder()
                        .partNumber(partNumber)
                        .eTag(uploadPartResponse.eTag())
                        .build()
                )
                
                position += currentPartSize
                partNumber++
            }
        }
        
        // Step 3: Complete multipart upload
        val completedMultipartUpload = CompletedMultipartUpload.builder()
            .parts(completedParts)
            .build()
        
        val completeRequest = CompleteMultipartUploadRequest.builder()
            .bucket(bucketName)
            .key(objectKey)
            .uploadId(uploadId)
            .multipartUpload(completedMultipartUpload)
            .build()
        
        s3Client.completeMultipartUpload(completeRequest)
        println("Multipart upload completed: $objectKey")
        
    } catch (e: Exception) {
        // Abort multipart upload on error
        val abortRequest = AbortMultipartUploadRequest.builder()
            .bucket(bucketName)
            .key(objectKey)
            .uploadId(uploadId)
            .build()
        
        s3Client.abortMultipartUpload(abortRequest)
        throw e
    }
}
```

### Listing In-Progress Uploads

```kotlin
fun listMultipartUploads(
    s3Client: S3Client,
    bucketName: String
): List<String> {
    val request = ListMultipartUploadsRequest.builder()
        .bucket(bucketName)
        .build()
    
    val response = s3Client.listMultipartUploads(request)
    return response.uploads().map { "${it.key()} (${it.uploadId()})" }
}
```

## Presigned URLs

Presigned URLs provide temporary access to objects without requiring AWS credentials.

### Generate Presigned URL for Upload

```kotlin
import software.amazon.awssdk.services.s3.presigner.S3Presigner
import software.amazon.awssdk.services.s3.presigner.model.PutObjectPresignRequest
import java.time.Duration

fun generatePresignedUploadUrl(
    bucketName: String,
    objectKey: String,
    expirationMinutes: Long = 15
): String {
    val presigner = S3Presigner.create()
    
    val putObjectRequest = PutObjectRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .build()
    
    val presignRequest = PutObjectPresignRequest.builder()
        .signatureDuration(Duration.ofMinutes(expirationMinutes))
        .putObjectRequest(putObjectRequest)
        .build()
    
    val presignedRequest = presigner.presignPutObject(presignRequest)
    presigner.close()
    
    return presignedRequest.url().toString()
}
```

### Generate Presigned URL for Download

```kotlin
import software.amazon.awssdk.services.s3.presigner.model.GetObjectPresignRequest

fun generatePresignedDownloadUrl(
    bucketName: String,
    objectKey: String,
    expirationMinutes: Long = 15
): String {
    val presigner = S3Presigner.create()
    
    val getObjectRequest = GetObjectRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .build()
    
    val presignRequest = GetObjectPresignRequest.builder()
        .signatureDuration(Duration.ofMinutes(expirationMinutes))
        .getObjectRequest(getObjectRequest)
        .build()
    
    val presignedRequest = presigner.presignGetObject(presignRequest)
    presigner.close()
    
    return presignedRequest.url().toString()
}
```

## MinIO Client Configuration

### Kotlin AWS SDK Configuration

```kotlin
import software.amazon.awssdk.auth.credentials.AwsBasicCredentials
import software.amazon.awssdk.auth.credentials.StaticCredentialsProvider
import software.amazon.awssdk.regions.Region
import software.amazon.awssdk.services.s3.S3Client
import software.amazon.awssdk.services.s3.S3Configuration
import java.net.URI

fun createMinIOClient(
    endpoint: String,
    accessKey: String,
    secretKey: String
): S3Client {
    val credentials = AwsBasicCredentials.create(accessKey, secretKey)
    
    val s3Configuration = S3Configuration.builder()
        .pathStyleAccessEnabled(true) // Required for MinIO
        .build()
    
    return S3Client.builder()
        .endpointOverride(URI.create(endpoint))
        .credentialsProvider(StaticCredentialsProvider.create(credentials))
        .region(Region.US_EAST_1) // MinIO doesn't use regions, but SDK requires it
        .serviceConfiguration(s3Configuration)
        .build()
}

// Usage
fun main() {
    val s3Client = createMinIOClient(
        endpoint = "http://localhost:9000",
        accessKey = "minioadmin",
        secretKey = "minioadmin"
    )
    
    // Use s3Client for operations
    val buckets = listBuckets(s3Client)
    println("Buckets: $buckets")
    
    s3Client.close()
}
```

### Connection Pooling Configuration

```kotlin
import software.amazon.awssdk.http.apache.ApacheHttpClient
import java.time.Duration

fun createMinIOClientWithPooling(
    endpoint: String,
    accessKey: String,
    secretKey: String
): S3Client {
    val credentials = AwsBasicCredentials.create(accessKey, secretKey)
    
    val httpClient = ApacheHttpClient.builder()
        .maxConnections(100)
        .connectionTimeout(Duration.ofSeconds(30))
        .socketTimeout(Duration.ofSeconds(30))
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
```

## Performance Optimization

### Best Practices

1. **Use Multipart Upload**: For objects > 100MB
2. **Parallel Uploads**: Upload multiple parts concurrently
3. **Connection Pooling**: Reuse HTTP connections
4. **Appropriate Part Size**: 5-10MB for multipart uploads
5. **Batch Operations**: Use bulk delete for multiple objects
6. **Compression**: Compress data before upload when appropriate
7. **CDN Integration**: Use CDN for frequently accessed objects

### Parallel Upload Example

```kotlin
import kotlinx.coroutines.*
import java.util.concurrent.ConcurrentHashMap

suspend fun parallelMultipartUpload(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    filePath: String,
    partSize: Long = 10 * 1024 * 1024, // 10MB
    maxConcurrency: Int = 4
) = coroutineScope {
    val file = File(filePath)
    val fileSize = file.length()
    
    // Initiate upload
    val initiateRequest = CreateMultipartUploadRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .build()
    
    val uploadId = s3Client.createMultipartUpload(initiateRequest).uploadId()
    
    try {
        val completedParts = ConcurrentHashMap<Int, CompletedPart>()
        val semaphore = Semaphore(maxConcurrency)
        
        val jobs = mutableListOf<Deferred<Unit>>()
        var partNumber = 1
        var position = 0L
        
        while (position < fileSize) {
            val currentPartSize = minOf(partSize, fileSize - position)
            val currentPartNumber = partNumber
            val currentPosition = position
            
            val job = async(Dispatchers.IO) {
                semaphore.acquire()
                try {
                    val buffer = ByteArray(currentPartSize.toInt())
                    RandomAccessFile(file, "r").use { raf ->
                        raf.seek(currentPosition)
                        raf.readFully(buffer)
                    }
                    
                    val uploadPartRequest = UploadPartRequest.builder()
                        .bucket(bucketName)
                        .key(objectKey)
                        .uploadId(uploadId)
                        .partNumber(currentPartNumber)
                        .build()
                    
                    val response = s3Client.uploadPart(
                        uploadPartRequest,
                        RequestBody.fromBytes(buffer)
                    )
                    
                    completedParts[currentPartNumber] = CompletedPart.builder()
                        .partNumber(currentPartNumber)
                        .eTag(response.eTag())
                        .build()
                } finally {
                    semaphore.release()
                }
            }
            
            jobs.add(job)
            position += currentPartSize
            partNumber++
        }
        
        // Wait for all uploads to complete
        jobs.awaitAll()
        
        // Complete multipart upload
        val sortedParts = completedParts.values.sortedBy { it.partNumber() }
        val completedUpload = CompletedMultipartUpload.builder()
            .parts(sortedParts)
            .build()
        
        val completeRequest = CompleteMultipartUploadRequest.builder()
            .bucket(bucketName)
            .key(objectKey)
            .uploadId(uploadId)
            .multipartUpload(completedUpload)
            .build()
        
        s3Client.completeMultipartUpload(completeRequest)
        
    } catch (e: Exception) {
        val abortRequest = AbortMultipartUploadRequest.builder()
            .bucket(bucketName)
            .key(objectKey)
            .uploadId(uploadId)
            .build()
        s3Client.abortMultipartUpload(abortRequest)
        throw e
    }
}
```

## Error Handling

### Common Error Codes

- `NoSuchBucket`: Bucket does not exist
- `NoSuchKey`: Object does not exist
- `AccessDenied`: Insufficient permissions
- `InvalidBucketName`: Bucket name violates naming rules
- `BucketAlreadyExists`: Bucket name already taken
- `EntityTooLarge`: Object exceeds size limit
- `InvalidPart`: Invalid part in multipart upload
- `NoSuchUpload`: Multipart upload ID not found

### Error Handling Example

```kotlin
import software.amazon.awssdk.services.s3.model.NoSuchBucketException
import software.amazon.awssdk.services.s3.model.NoSuchKeyException
import software.amazon.awssdk.services.s3.model.S3Exception

fun safeGetObject(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String
): ByteArray? {
    return try {
        val request = GetObjectRequest.builder()
            .bucket(bucketName)
            .key(objectKey)
            .build()
        
        s3Client.getObjectAsBytes(request).asByteArray()
        
    } catch (e: NoSuchBucketException) {
        println("Bucket not found: $bucketName")
        null
    } catch (e: NoSuchKeyException) {
        println("Object not found: $objectKey")
        null
    } catch (e: S3Exception) {
        println("S3 error: ${e.awsErrorDetails().errorCode()} - ${e.message}")
        null
    } catch (e: Exception) {
        println("Unexpected error: ${e.message}")
        null
    }
}
```

## References

- [MinIO Official Documentation](https://min.io/docs/minio/linux/index.html)
- [AWS S3 API Reference](https://docs.aws.amazon.com/AmazonS3/latest/API/Welcome.html)
- [MinIO GitHub Repository](https://github.com/minio/minio)
- [AWS SDK for Java Documentation](https://docs.aws.amazon.com/sdk-for-java/latest/developer-guide/home.html)
