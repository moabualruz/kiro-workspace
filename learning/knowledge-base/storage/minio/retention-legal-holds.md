# MinIO Retention Policies and Legal Holds

## Overview

MinIO provides robust retention and legal hold capabilities to meet regulatory compliance requirements and support legal discovery processes. This guide covers retention policies, legal holds, and compliance scenarios.

## Retention Policies

Retention policies enforce Write-Once-Read-Many (WORM) protection for a specified period, preventing object deletion or modification.

### Retention Modes

**1. Governance Mode**

- Users with special permissions can override retention
- Suitable for operational flexibility
- Can be shortened or removed with `s3:BypassGovernanceRetention` permission
- Use case: Internal data retention policies

**2. Compliance Mode**

- No one can override retention, including root user
- Strictest protection level
- Cannot be shortened or removed until expiration
- Use case: Regulatory compliance (SEC, FINRA, HIPAA)

### Setting Retention Policies

**Bucket-Level Default Retention**:

```bash
# Set default 7-year retention in compliance mode
mc retention set --default COMPLIANCE "7y" myminio/compliance-bucket

# Set default 90-day retention in governance mode
mc retention set --default GOVERNANCE "90d" myminio/governance-bucket

# View bucket retention configuration
mc retention info myminio/my-bucket
```

**Object-Level Retention (Kotlin)**:

```kotlin
import software.amazon.awssdk.services.s3.S3Client
import software.amazon.awssdk.services.s3.model.*
import java.time.Instant
import java.time.temporal.ChronoUnit

class RetentionManager(private val s3Client: S3Client) {
    
    fun setObjectRetention(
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
        println("Retention set until: $retainUntilDate (mode: $mode)")
    }
    
    fun getObjectRetention(
        bucketName: String,
        objectKey: String,
        versionId: String
    ): RetentionInfo? {
        return try {
            val request = GetObjectRetentionRequest.builder()
                .bucket(bucketName)
                .key(objectKey)
                .versionId(versionId)
                .build()
            
            val response = s3Client.getObjectRetention(request)
            val retention = response.retention()
            
            RetentionInfo(
                mode = retention.mode(),
                retainUntilDate = retention.retainUntilDate()
            )
        } catch (e: NoSuchObjectLockConfigurationException) {
            null
        }
    }
    
    fun extendRetention(
        bucketName: String,
        objectKey: String,
        versionId: String,
        additionalDays: Long
    ) {
        val currentRetention = getObjectRetention(bucketName, objectKey, versionId)
            ?: throw IllegalStateException("No retention set on object")
        
        val newRetainUntilDate = currentRetention.retainUntilDate
            .plus(additionalDays, ChronoUnit.DAYS)
        
        val retention = ObjectLockRetention.builder()
            .mode(currentRetention.mode)
            .retainUntilDate(newRetainUntilDate)
            .build()
        
        val request = PutObjectRetentionRequest.builder()
            .bucket(bucketName)
            .key(objectKey)
            .versionId(versionId)
            .retention(retention)
            .build()
        
        s3Client.putObjectRetention(request)
        println("Retention extended to: $newRetainUntilDate")
    }
}

data class RetentionInfo(
    val mode: ObjectLockRetentionMode,
    val retainUntilDate: Instant
)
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

fun shortenGovernanceRetention(
    s3Client: S3Client,
    bucketName: String,
    objectKey: String,
    versionId: String,
    newRetentionDays: Long
) {
    val newRetainUntilDate = Instant.now().plus(newRetentionDays, ChronoUnit.DAYS)
    
    val retention = ObjectLockRetention.builder()
        .mode(ObjectLockRetentionMode.GOVERNANCE)
        .retainUntilDate(newRetainUntilDate)
        .build()
    
    val request = PutObjectRetentionRequest.builder()
        .bucket(bucketName)
        .key(objectKey)
        .versionId(versionId)
        .retention(retention)
        .bypassGovernanceRetention(true)
        .build()
    
    s3Client.putObjectRetention(request)
    println("Governance retention shortened to: $newRetainUntilDate")
}
```

## Legal Holds

Legal holds provide indefinite WORM protection independent of retention periods. They're typically used for legal discovery and litigation.

### Legal Hold Characteristics

- **Independent of retention**: Can be applied even without retention policy
- **Indefinite protection**: No expiration date
- **Explicit removal**: Must be manually removed
- **Stackable**: Can coexist with retention policies
- **Immediate effect**: Takes effect immediately upon application

### Managing Legal Holds

**Set Legal Hold (mc)**:

```bash
# Enable legal hold
mc legalhold set myminio/my-bucket/object.txt

# Disable legal hold
mc legalhold clear myminio/my-bucket/object.txt

# Check legal hold status
mc legalhold info myminio/my-bucket/object.txt
```

**Legal Hold Management (Kotlin)**:

```kotlin
class LegalHoldManager(private val s3Client: S3Client) {
    
    fun setLegalHold(
        bucketName: String,
        objectKey: String,
        versionId: String,
        enabled: Boolean
    ) {
        val legalHold = ObjectLockLegalHold.builder()
            .status(
                if (enabled) ObjectLockLegalHoldStatus.ON 
                else ObjectLockLegalHoldStatus.OFF
            )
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
    
    fun getLegalHoldStatus(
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
    
    fun bulkSetLegalHold(
        bucketName: String,
        objectKeys: List<String>,
        enabled: Boolean
    ): BulkOperationResult {
        var successCount = 0
        var failureCount = 0
        val failures = mutableListOf<String>()
        
        objectKeys.forEach { objectKey ->
            try {
                // Get all versions
                val versions = listObjectVersions(bucketName, objectKey)
                
                versions.forEach { version ->
                    setLegalHold(bucketName, objectKey, version.versionId, enabled)
                }
                
                successCount++
            } catch (e: Exception) {
                failureCount++
                failures.add("$objectKey: ${e.message}")
            }
        }
        
        return BulkOperationResult(successCount, failureCount, failures)
    }
    
    private fun listObjectVersions(
        bucketName: String,
        objectKey: String
    ): List<ObjectVersionInfo> {
        val request = ListObjectVersionsRequest.builder()
            .bucket(bucketName)
            .prefix(objectKey)
            .build()
        
        val response = s3Client.listObjectVersions(request)
        
        return response.versions()
            .filter { it.key() == objectKey }
            .map { ObjectVersionInfo(it.key(), it.versionId()) }
    }
}

data class BulkOperationResult(
    val successCount: Int,
    val failureCount: Int,
    val failures: List<String>
)

data class ObjectVersionInfo(
    val key: String,
    val versionId: String
)
```

## Compliance Scenarios

### Scenario 1: Financial Records (SEC 17a-4(f))

SEC 17a-4(f) requires broker-dealers to retain records for 6 years with WORM protection.

```kotlin
class SECComplianceManager(private val s3Client: S3Client) {
    
    private val bucketName = "sec-records"
    private val retentionYears = 6L
    
    fun initializeBucket() {
        // Create bucket with object locking
        val createRequest = CreateBucketRequest.builder()
            .bucket(bucketName)
            .objectLockEnabledForBucket(true)
            .build()
        
        s3Client.createBucket(createRequest)
        
        // Set default 6-year compliance retention
        setDefaultRetention(
            s3Client,
            bucketName,
            days = (retentionYears * 365).toInt(),
            mode = ObjectLockRetentionMode.COMPLIANCE
        )
    }
    
    fun storeRecord(
        recordId: String,
        recordType: String,
        data: ByteArray,
        metadata: Map<String, String>
    ): String {
        val objectKey = "records/$recordType/$recordId"
        
        val enrichedMetadata = metadata + mapOf(
            "record-type" to recordType,
            "compliance" to "SEC-17a-4f",
            "retention-years" to retentionYears.toString()
        )
        
        val request = PutObjectRequest.builder()
            .bucket(bucketName)
            .key(objectKey)
            .metadata(enrichedMetadata)
            .build()
        
        val response = s3Client.putObject(request, RequestBody.fromBytes(data))
        
        // Log for audit trail
        logCompliance("STORE", recordId, recordType, response.versionId())
        
        return response.versionId()
    }
    
    private fun logCompliance(
        operation: String,
        recordId: String,
        recordType: String,
        versionId: String
    ) {
        println("COMPLIANCE LOG: $operation - Record: $recordId, Type: $recordType, Version: $versionId")
    }
}
```

### Scenario 2: Healthcare Records (HIPAA)

HIPAA requires healthcare records to be retained for 6 years with proper access controls.

```kotlin
class HIPAAComplianceManager(private val s3Client: S3Client) {
    
    private val bucketName = "hipaa-records"
    
    fun initializeBucket() {
        createBucketWithLocking(s3Client, bucketName)
        
        // 6-year retention for HIPAA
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
        encryptionKeyId: String
    ): String {
        val objectKey = "patients/$patientId/$recordType/${System.currentTimeMillis()}"
        
        val request = PutObjectRequest.builder()
            .bucket(bucketName)
            .key(objectKey)
            .metadata(mapOf(
                "patient-id" to patientId,
                "record-type" to recordType,
                "phi" to "true",
                "compliance" to "HIPAA"
            ))
            .serverSideEncryption(ServerSideEncryption.AWS_KMS)
            .ssekmsKeyId(encryptionKeyId)
            .build()
        
        val response = s3Client.putObject(request, RequestBody.fromBytes(data))
        
        // Audit log
        auditLog("STORE_PHI", patientId, objectKey, response.versionId())
        
        return response.versionId()
    }
    
    fun placeBreachHold(patientId: String) {
        // In case of data breach, place legal hold on all patient records
        val prefix = "patients/$patientId/"
        val objects = listObjectsWithPrefix(bucketName, prefix)
        
        val legalHoldManager = LegalHoldManager(s3Client)
        
        objects.forEach { objectKey ->
            val versions = listObjectVersions(bucketName, objectKey)
            versions.forEach { version ->
                legalHoldManager.setLegalHold(
                    bucketName,
                    objectKey,
                    version.versionId,
                    enabled = true
                )
            }
        }
        
        auditLog("BREACH_HOLD", patientId, "all-records", "N/A")
    }
    
    private fun auditLog(
        operation: String,
        patientId: String,
        objectKey: String,
        versionId: String
    ) {
        println("HIPAA AUDIT: $operation - Patient: $patientId, Object: $objectKey, Version: $versionId")
    }
    
    private fun listObjectsWithPrefix(
        bucketName: String,
        prefix: String
    ): List<String> {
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
        // Implementation from LegalHoldManager
        return emptyList()
    }
}
```

### Scenario 3: Legal Discovery

```kotlin
class LegalDiscoveryManager(
    private val s3Client: S3Client,
    private val legalHoldManager: LegalHoldManager
) {
    
    fun initiateDiscovery(
        caseId: String,
        searchCriteria: DiscoverySearchCriteria
    ): DiscoveryCase {
        // Search for relevant objects
        val relevantObjects = searchObjects(searchCriteria)
        
        // Place legal hold on all relevant objects
        relevantObjects.forEach { (bucketName, objectKey, versionId) ->
            legalHoldManager.setLegalHold(bucketName, objectKey, versionId, enabled = true)
            
            // Tag with case ID
            tagObject(bucketName, objectKey, versionId, mapOf(
                "legal-case-id" to caseId,
                "discovery-date" to Instant.now().toString()
            ))
        }
        
        val discoveryCase = DiscoveryCase(
            caseId = caseId,
            objectCount = relevantObjects.size,
            initiatedAt = Instant.now(),
            status = DiscoveryStatus.ACTIVE
        )
        
        // Store case metadata
        storeCaseMetadata(discoveryCase)
        
        return discoveryCase
    }
    
    fun closeDiscovery(caseId: String) {
        // Find all objects with case ID tag
        val caseObjects = findObjectsByTag("legal-case-id", caseId)
        
        // Remove legal holds
        caseObjects.forEach { (bucketName, objectKey, versionId) ->
            legalHoldManager.setLegalHold(bucketName, objectKey, versionId, enabled = false)
        }
        
        // Update case status
        updateCaseStatus(caseId, DiscoveryStatus.CLOSED)
        
        println("Discovery case closed: $caseId (${caseObjects.size} objects released)")
    }
    
    fun exportDiscoveryData(caseId: String, exportPath: String) {
        val caseObjects = findObjectsByTag("legal-case-id", caseId)
        
        caseObjects.forEach { (bucketName, objectKey, versionId) ->
            val data = downloadObject(bucketName, objectKey, versionId)
            val exportFile = "$exportPath/$objectKey"
            
            // Write to export location
            File(exportFile).apply {
                parentFile.mkdirs()
                writeBytes(data)
            }
        }
        
        println("Exported ${caseObjects.size} objects for case: $caseId")
    }
    
    private fun searchObjects(criteria: DiscoverySearchCriteria): List<ObjectLocation> {
        // Implementation would search based on criteria
        return emptyList()
    }
    
    private fun tagObject(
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
        tagKey: String,
        tagValue: String
    ): List<ObjectLocation> {
        // Implementation would query all objects and filter by tag
        return emptyList()
    }
    
    private fun storeCaseMetadata(case: DiscoveryCase) {
        // Store case metadata in database or separate bucket
    }
    
    private fun updateCaseStatus(caseId: String, status: DiscoveryStatus) {
        // Update case status in database
    }
    
    private fun downloadObject(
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
}

data class DiscoverySearchCriteria(
    val dateRange: Pair<Instant, Instant>?,
    val keywords: List<String>?,
    val metadata: Map<String, String>?
)

data class DiscoveryCase(
    val caseId: String,
    val objectCount: Int,
    val initiatedAt: Instant,
    val status: DiscoveryStatus
)

data class ObjectLocation(
    val bucketName: String,
    val objectKey: String,
    val versionId: String
)

enum class DiscoveryStatus {
    ACTIVE,
    CLOSED
}
```

## Multi-Tenant Retention Management

```kotlin
class MultiTenantRetentionManager(private val s3Client: S3Client) {
    
    fun createTenantBucket(
        tenantId: String,
        retentionConfig: TenantRetentionConfig
    ) {
        val bucketName = "tenant-$tenantId"
        
        // Create bucket with locking
        createBucketWithLocking(s3Client, bucketName)
        
        // Set tenant-specific retention
        setDefaultRetention(
            s3Client,
            bucketName,
            days = retentionConfig.retentionDays,
            mode = retentionConfig.retentionMode
        )
        
        // Tag bucket with tenant info
        tagBucket(bucketName, mapOf(
            "tenant-id" to tenantId,
            "retention-days" to retentionConfig.retentionDays.toString(),
            "retention-mode" to retentionConfig.retentionMode.toString()
        ))
    }
    
    fun updateTenantRetention(
        tenantId: String,
        newRetentionDays: Int
    ) {
        val bucketName = "tenant-$tenantId"
        
        // Can only extend retention in compliance mode
        val currentConfig = getBucketRetentionConfig(bucketName)
        
        if (currentConfig.retentionMode == ObjectLockRetentionMode.COMPLIANCE &&
            newRetentionDays < currentConfig.retentionDays) {
            throw IllegalArgumentException("Cannot shorten compliance mode retention")
        }
        
        setDefaultRetention(
            s3Client,
            bucketName,
            days = newRetentionDays,
            mode = currentConfig.retentionMode
        )
    }
    
    private fun getBucketRetentionConfig(bucketName: String): TenantRetentionConfig {
        // Implementation would retrieve current configuration
        return TenantRetentionConfig(365, ObjectLockRetentionMode.GOVERNANCE)
    }
    
    private fun tagBucket(bucketName: String, tags: Map<String, String>) {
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

data class TenantRetentionConfig(
    val retentionDays: Int,
    val retentionMode: ObjectLockRetentionMode
)
```

## Best Practices

### Retention Policies

1. **Choose the right mode**:
   - Use **Governance** for operational flexibility
   - Use **Compliance** for strict regulatory requirements

2. **Set appropriate periods**:
   - Align with regulatory requirements
   - Consider business needs
   - Account for legal discovery periods

3. **Document policies**:
   - Retention schedules
   - Governance bypass procedures
   - Compliance requirements

4. **Test before production**:
   - Verify retention behavior
   - Test governance bypass
   - Validate compliance restrictions

5. **Monitor and audit**:
   - Track retention operations
   - Alert on bypass attempts
   - Regular compliance reviews

### Legal Holds

1. **Clear procedures**:
   - Document when to apply legal holds
   - Define authorization process
   - Establish removal criteria

2. **Track legal holds**:
   - Use tags to track case IDs
   - Maintain case metadata
   - Regular status reviews

3. **Coordinate with legal team**:
   - Establish communication channels
   - Define escalation procedures
   - Document all actions

4. **Audit trail**:
   - Log all legal hold operations
   - Track who applied/removed holds
   - Maintain case history

5. **Regular reviews**:
   - Periodically review active holds
   - Remove holds when cases close
   - Clean up stale holds

## Troubleshooting

### Common Issues

**Issue**: Cannot delete object with retention

```
Error: Access Denied - Object is under retention
```

**Solution**: Wait for retention period to expire or use governance bypass if applicable

**Issue**: Cannot shorten compliance retention

```
Error: Cannot shorten compliance mode retention
```

**Solution**: Compliance retention can only be extended, never shortened

**Issue**: Legal hold prevents deletion

```
Error: Object is under legal hold
```

**Solution**: Remove legal hold before attempting deletion

## References

- [MinIO Object Locking Documentation](https://min.io/docs/minio/linux/administration/object-management/object-retention.html)
- [SEC 17a-4(f) Requirements](https://www.sec.gov/rules/interp/34-47806.htm)
- [FINRA 4511 Requirements](https://www.finra.org/rules-guidance/rulebooks/finra-rules/4511)
- [HIPAA Record Retention](https://www.hhs.gov/hipaa/for-professionals/privacy/guidance/record-retention/index.html)
