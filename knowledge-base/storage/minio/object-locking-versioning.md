# MinIO Object Locking and Versioning

## Overview

MinIO provides comprehensive object locking and versioning capabilities to ensure data immutability, compliance, and protection against accidental or malicious deletion. These features are essential for meeting regulatory requirements such as SEC 17a-4(f), FINRA 4511(C), and CFTC 1.31(c)-(d).

## Bucket Versioning

Versioning allows you to preserve, retrieve, and restore every version of every object stored in a bucket. When enabled, MinIO automatically creates a unique version ID for each object.

### Benefits of Versioning

- **Protection against accidental deletion**: Deleted objects become delete markers
- **Protection against overwrites**: Previous versions are preserved
- **Audit trail**: Track all changes to objects
- **Recovery**: Restore previous versions of objects
- **Compliance**: Meet regulatory requirements for data retention

### Versioning States

A bucket can be in one of three versioning states:

1. **Unversioned** (default): No versioning, objects can be overwritten
2. **Versioning-enabled**: All objects receive version IDs
3. **Versioning-suspended**: New objects don't receive version IDs, but existing versions are preserved

### Enabling Versioning

**Using MinIO Client (mc)**:

```bash
# Enable versioning
mc version enable myminio/my-bucket

# Check versioning status
mc version info myminio/my-bucket

# Suspend versioning
mc version suspend myminio/my-bucket
```

**Using Kotlin AWS SDK**:

```kotlin
import software.amazon.awssdk.services.s3.S3Client
import software.amazon.awssdk.services.s3.model.*

fun enableVersioning(s3Client: S3Client, bucketName: String) {
    val versioningConfiguration = VersioningConfiguration.builder()
        .status(BucketVersioningStatus.ENABLED)
        .build()
    
    val request = PutBucketVersioningRequest.builder()
        .bucket(bucketName)
        .versioningConfiguration(versioningConfiguration)
        .build()
    
    s3Client.putBucketVersioning(request)
    println("Versioning enabled for bucket: $bucketName")
}

fun getVersioningStatus(s3Client: S3Client, bucketName: String): String {
    val request = GetBucketVersioningRequest.builder()
        .bucket(bucketName)
        .build()
    
    val response = s3Client.getBucketVersioning(request)
    return response.status()?.toString() ?: "Unversioned"
}
```

### Working with Versioned Objects

**Upload Object (creates new version)**:

```kotlin
fun uploadVersionedObject(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    data: ByteArray
): String {
    val request = PutObjectRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .build()
    
    val response = s3Client.putObject(request, RequestBody.fromBytes(data))
    val versionId = response.versionId()
    
    println("Object uploaded with version ID: $versionId")
    return versionId
}
```

**List Object Versions**:

```kotlin
fun listObjectVersions(
    s3Client: S3Client,
    bucketName: String,
    prefix: String? = null
): List<ObjectVersion> {
    val requestBuilder = ListObjectVersionsRequest.builder()
        .bucket(bucketName)
    
    prefix?.let { requestBuilder.prefix(it) }
    
    val response = s3Client.listObjectVersions(requestBuilder.build())
    
    return response.versions().map { version ->
        ObjectVersion(
            key = version.key(),
            versionId = version.versionId(),
            isLatest = version.isLatest(),
            lastModified = version.lastModified(),
            size = version.size()
        )
    }
}

data class ObjectVersion(
    val key: String,
    val versionId: String,
    val isLatest: Boolean,
    val lastModified: java.time.Instant,
    val size: Long
)
```

**Get Specific Version**:

```kotlin
fun getObjectVersion(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    versionId: String
): ByteArray {
    val request = GetObjectRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .versionId(versionId)
        .build()
    
    return s3Client.getObjectAsBytes(request).asByteArray()
}
```

**Delete Specific Version (permanent)**:

```kotlin
fun deleteObjectVersion(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    versionId: String
) {
    val request = DeleteObjectRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .versionId(versionId)
        .build()
    
    s3Client.deleteObject(request)
    println("Version $versionId of $objectKey permanently deleted")
}
```

**Delete Object (creates delete marker)**:

```kotlin
fun deleteObject(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String
): String {
    val request = DeleteObjectRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .build()
    
    val response = s3Client.deleteObject(request)
    val deleteMarkerVersionId = response.versionId()
    
    println("Delete marker created with version ID: $deleteMarkerVersionId")
    return deleteMarkerVersionId
}
```

**Restore Deleted Object (remove delete marker)**:

```kotlin
fun restoreDeletedObject(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    deleteMarkerVersionId: String
) {
    // Delete the delete marker to restore the object
    deleteObjectVersion(s3Client, bucketName, objectKey, deleteMarkerVersionId)
    println("Object restored: $objectKey")
}
```

## Object Locking (WORM)

Object locking provides Write-Once-Read-Many (WORM) protection to prevent objects from being deleted or overwritten for a fixed amount of time or indefinitely.

### Key Concepts

**Retention Modes**:

1. **Governance Mode**: Users with special permissions can override retention
2. **Compliance Mode**: No one, including root user, can delete or modify the object

**Retention Types**:

1. **Retention Period**: Time-based protection (days or years)
2. **Legal Hold**: Indefinite protection until explicitly removed

### Prerequisites

- Object locking must be enabled at bucket creation time
- Versioning is automatically enabled with object locking
- Cannot be disabled once enabled

### Creating Bucket with Object Locking

**Using MinIO Client (mc)**:

```bash
# Create bucket with object locking enabled
mc mb --with-lock myminio/locked-bucket

# Verify object locking is enabled
mc version info myminio/locked-bucket
```

**Using Kotlin AWS SDK**:

```kotlin
fun createBucketWithLocking(s3Client: S3Client, bucketName: String) {
    val request = CreateBucketRequest.builder()
        .bucket(bucketName)
        .objectLockEnabledForBucket(true)
        .build()
    
    s3Client.createBucket(request)
    println("Bucket created with object locking: $bucketName")
}
```

### Default Bucket Retention

Set a default retention policy for all objects in a bucket:

```kotlin
import software.amazon.awssdk.services.s3.model.*

fun setDefaultRetention(
    s3Client: S3Client,
    bucketName: String,
    days: Int,
    mode: ObjectLockRetentionMode
) {
    val defaultRetention = DefaultRetention.builder()
        .mode(mode)
        .days(days)
        .build()
    
    val lockConfiguration = ObjectLockConfiguration.builder()
        .objectLockEnabled(ObjectLockEnabled.ENABLED)
        .rule(
            ObjectLockRule.builder()
                .defaultRetention(defaultRetention)
                .build()
        )
        .build()
    
    val request = PutObjectLockConfigurationRequest.builder()
        .bucket(bucketName)
        .objectLockConfiguration(lockConfiguration)
        .build()
    
    s3Client.putObjectLockConfiguration(request)
    println("Default retention set: $days days in $mode mode")
}
```

### Object-Level Retention

Apply retention to individual objects:

**Upload with Retention**:

```kotlin
import java.time.Instant
import java.time.temporal.ChronoUnit

fun uploadWithRetention(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    data: ByteArray,
    retentionDays: Long,
    mode: ObjectLockRetentionMode
): String {
    val retainUntilDate = Instant.now().plus(retentionDays, ChronoUnit.DAYS)
    
    val request = PutObjectRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .objectLockMode(mode)
        .objectLockRetainUntilDate(retainUntilDate)
        .build()
    
    val response = s3Client.putObject(request, RequestBody.fromBytes(data))
    println("Object uploaded with retention until: $retainUntilDate")
    
    return response.versionId()
}
```

**Set Retention on Existing Object**:

```kotlin
fun setObjectRetention(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    versionId: String,
    retentionDays: Long,
    mode: ObjectLockRetentionMode
) {
    val retainUntilDate = Instant.now().plus(retentionDays, ChronoUnit.DAYS)
    
    val retention = ObjectLockRetention.builder()
        .mode(mode)
        .retainUntilDate(retainUntilDate)
        .build()
    
    val request = PutObjectRetentionRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .versionId(versionId)
        .retention(retention)
        .build()
    
    s3Client.putObjectRetention(request)
    println("Retention set until: $retainUntilDate")
}
```

**Get Object Retention**:

```kotlin
fun getObjectRetention(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    versionId: String
): ObjectLockRetention? {
    return try {
        val request = GetObjectRetentionRequest.builder()
            .bucket(bucketName)
            .key(objectKey)
            .versionId(versionId)
            .build()
        
        val response = s3Client.getObjectRetention(request)
        response.retention()
        
    } catch (e: NoSuchObjectLockConfigurationException) {
        null
    }
}
```

### Governance Mode Override

Users with `s3:BypassGovernanceRetention` permission can override governance mode:

```kotlin
fun deleteWithGovernanceBypass(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    versionId: String
) {
    val request = DeleteObjectRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .versionId(versionId)
        .bypassGovernanceRetention(true)
        .build()
    
    s3Client.deleteObject(request)
    println("Object deleted with governance bypass")
}
```

### Legal Hold

Legal hold provides indefinite WORM protection independent of retention periods:

**Set Legal Hold**:

```kotlin
fun setLegalHold(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    versionId: String,
    enabled: Boolean
) {
    val legalHold = ObjectLockLegalHold.builder()
        .status(if (enabled) ObjectLockLegalHoldStatus.ON else ObjectLockLegalHoldStatus.OFF)
        .build()
    
    val request = PutObjectLegalHoldRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .versionId(versionId)
        .legalHold(legalHold)
        .build()
    
    s3Client.putObjectLegalHold(request)
    println("Legal hold ${if (enabled) "enabled" else "disabled"}")
}
```

**Get Legal Hold Status**:

```kotlin
fun getLegalHoldStatus(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    versionId: String
): Boolean {
    val request = GetObjectLegalHoldRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .versionId(versionId)
        .build()
    
    val response = s3Client.getObjectLegalHold(request)
    return response.legalHold().status() == ObjectLockLegalHoldStatus.ON
}
```

**Upload with Legal Hold**:

```kotlin
fun uploadWithLegalHold(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    data: ByteArray
): String {
    val request = PutObjectRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .objectLockLegalHoldStatus(ObjectLockLegalHoldStatus.ON)
        .build()
    
    val response = s3Client.putObject(request, RequestBody.fromBytes(data))
    println("Object uploaded with legal hold")
    
    return response.versionId()
}
```

## Compliance Scenarios

### Scenario 1: Financial Records (SEC 17a-4(f))

```kotlin
class FinancialRecordsStorage(private val s3Client: S3Client) {
    
    private val bucketName = "financial-records"
    
    fun initializeBucket() {
        // Create bucket with object locking
        createBucketWithLocking(s3Client, bucketName)
        
        // Set 7-year retention in compliance mode
        setDefaultRetention(
            s3Client,
            bucketName,
            days = 7 * 365,
            mode = ObjectLockRetentionMode.COMPLIANCE
        )
    }
    
    fun storeFinancialRecord(
        recordId: String,
        data: ByteArray,
        metadata: Map<String, String>
    ): String {
        val objectKey = "records/$recordId"
        
        val request = PutObjectRequest.builder()
            .bucket(bucketName)
            .key(objectKey)
            .metadata(metadata)
            .build()
        
        val response = s3Client.putObject(request, RequestBody.fromBytes(data))
        
        println("Financial record stored: $recordId (version: ${response.versionId()})")
        return response.versionId()
    }
}
```

### Scenario 2: Legal Discovery Hold

```kotlin
class LegalDiscoveryManager(private val s3Client: S3Client) {
    
    fun placeLegalHold(
        bucketName: String,
        objectKeys: List<String>,
        caseId: String
    ) {
        objectKeys.forEach { objectKey ->
            // Get all versions of the object
            val versions = listObjectVersions(s3Client, bucketName, objectKey)
            
            // Place legal hold on all versions
            versions.forEach { version ->
                setLegalHold(
                    s3Client,
                    bucketName,
                    version.key,
                    version.versionId,
                    enabled = true
                )
                
                // Tag with case ID for tracking
                tagObjectVersion(
                    s3Client,
                    bucketName,
                    version.key,
                    version.versionId,
                    mapOf("legal-hold-case" to caseId)
                )
            }
        }
        
        println("Legal hold placed on ${objectKeys.size} objects for case: $caseId")
    }
    
    fun releaseLegalHold(
        bucketName: String,
        caseId: String
    ) {
        // Find all objects with the case ID tag
        val objectsWithHold = findObjectsByTag(bucketName, "legal-hold-case", caseId)
        
        objectsWithHold.forEach { (objectKey, versionId) ->
            setLegalHold(
                s3Client,
                bucketName,
                objectKey,
                versionId,
                enabled = false
            )
        }
        
        println("Legal hold released for case: $caseId")
    }
    
    private fun tagObjectVersion(
        s3Client: S3Client,
        bucketName: String,
        objectKey: String,
        versionId: String,
        tags: Map<String, String>
    ) {
        val tagging = Tagging.builder()
            .tagSet(tags.map { (key, value) ->
                Tag.builder().key(key).value(value).build()
            })
            .build()
        
        val request = PutObjectTaggingRequest.builder()
            .bucket(bucketName)
            .key(objectKey)
            .versionId(versionId)
            .tagging(tagging)
            .build()
        
        s3Client.putObjectTagging(request)
    }
    
    private fun findObjectsByTag(
        bucketName: String,
        tagKey: String,
        tagValue: String
    ): List<Pair<String, String>> {
        // Implementation would query all objects and filter by tag
        // This is a simplified example
        return emptyList()
    }
}
```

### Scenario 3: Healthcare Records (HIPAA)

```kotlin
class HealthcareRecordsStorage(private val s3Client: S3Client) {
    
    private val bucketName = "healthcare-records"
    
    fun initializeBucket() {
        createBucketWithLocking(s3Client, bucketName)
        
        // 6-year retention for HIPAA compliance
        setDefaultRetention(
            s3Client,
            bucketName,
            days = 6 * 365,
            mode = ObjectLockRetentionMode.COMPLIANCE
        )
    }
    
    fun storePatientRecord(
        patientId: String,
        recordType: String,
        data: ByteArray,
        encryptionKey: String
    ): String {
        val objectKey = "patients/$patientId/$recordType/${System.currentTimeMillis()}"
        
        val request = PutObjectRequest.builder()
            .bucket(bucketName)
            .key(objectKey)
            .metadata(mapOf(
                "patient-id" to patientId,
                "record-type" to recordType,
                "encrypted" to "true"
            ))
            .serverSideEncryption(ServerSideEncryption.AWS_KMS)
            .ssekmsKeyId(encryptionKey)
            .build()
        
        val response = s3Client.putObject(request, RequestBody.fromBytes(data))
        
        println("Healthcare record stored: $objectKey")
        return response.versionId()
    }
}
```

## Best Practices

### Versioning Best Practices

1. **Enable versioning early**: Enable before storing critical data
2. **Monitor storage costs**: Versioning increases storage usage
3. **Implement lifecycle policies**: Automatically delete old versions
4. **Use delete markers wisely**: Understand the difference between soft and hard deletes
5. **Regular audits**: Review versioned objects periodically

### Object Locking Best Practices

1. **Choose the right mode**:
   - Use **Governance** for operational flexibility
   - Use **Compliance** for strict regulatory requirements

2. **Set appropriate retention periods**:
   - Align with regulatory requirements
   - Consider business needs
   - Account for legal discovery periods

3. **Use legal holds for investigations**:
   - Independent of retention periods
   - Can be applied and removed as needed
   - Track with metadata/tags

4. **Test before production**:
   - Verify retention behavior
   - Test governance bypass procedures
   - Validate compliance mode restrictions

5. **Document policies**:
   - Retention schedules
   - Legal hold procedures
   - Governance bypass authorization

6. **Monitor and audit**:
   - Track object lock operations
   - Alert on bypass attempts
   - Regular compliance reviews

### Multi-Tenant Considerations

```kotlin
class MultiTenantVersioningManager(private val s3Client: S3Client) {
    
    fun createTenantBucket(
        tenantId: String,
        retentionDays: Int,
        retentionMode: ObjectLockRetentionMode
    ) {
        val bucketName = "tenant-$tenantId"
        
        // Create bucket with locking
        createBucketWithLocking(s3Client, bucketName)
        
        // Set tenant-specific retention
        setDefaultRetention(s3Client, bucketName, retentionDays, retentionMode)
        
        // Tag bucket with tenant ID
        tagBucket(s3Client, bucketName, mapOf("tenant-id" to tenantId))
    }
    
    fun uploadTenantObject(
        tenantId: String,
        objectKey: String,
        data: ByteArray,
        metadata: Map<String, String>
    ): String {
        val bucketName = "tenant-$tenantId"
        
        val enrichedMetadata = metadata + mapOf("tenant-id" to tenantId)
        
        val request = PutObjectRequest.builder()
            .bucket(bucketName)
            .key(objectKey)
            .metadata(enrichedMetadata)
            .build()
        
        val response = s3Client.putObject(request, RequestBody.fromBytes(data))
        return response.versionId()
    }
    
    private fun tagBucket(
        s3Client: S3Client,
        bucketName: String,
        tags: Map<String, String>
    ) {
        val tagging = Tagging.builder()
            .tagSet(tags.map { (key, value) ->
                Tag.builder().key(key).value(value).build()
            })
            .build()
        
        val request = PutBucketTaggingRequest.builder()
            .bucket(bucketName)
            .tagging(tagging)
            .build()
        
        s3Client.putBucketTagging(request)
    }
}
```

## Troubleshooting

### Common Issues

**Issue**: Cannot delete object with retention

```
Error: Access Denied - Object is under retention
```

**Solution**: Wait for retention period to expire or use governance bypass if applicable

**Issue**: Cannot enable object locking on existing bucket

```
Error: Object locking can only be enabled at bucket creation
```

**Solution**: Create new bucket with locking enabled and migrate data

**Issue**: Versioning increases storage costs
**Solution**: Implement lifecycle policies to delete old versions automatically

## References

- [MinIO Object Locking Documentation](https://min.io/docs/minio/linux/administration/object-management/object-retention.html)
- [MinIO Versioning Documentation](https://min.io/docs/minio/linux/administration/object-management/object-versioning.html)
- [SEC 17a-4(f) Compliance](https://www.sec.gov/rules/interp/34-47806.htm)
- [FINRA 4511 Requirements](https://www.finra.org/rules-guidance/rulebooks/finra-rules/4511)
- [AWS S3 Object Lock](https://docs.aws.amazon.com/AmazonS3/latest/userguide/object-lock.html)
