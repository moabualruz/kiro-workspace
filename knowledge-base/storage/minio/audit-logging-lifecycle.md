# MinIO Audit Logging and Lifecycle Policies

## Overview

This guide covers MinIO's audit logging capabilities for compliance and security monitoring, as well as lifecycle management policies for automated data tiering and expiration.

## Audit Logging

### Purpose

Audit logging provides a comprehensive record of all API operations performed on MinIO, essential for:

- Security monitoring and incident response
- Compliance requirements (HIPAA, SOC 2, GDPR)
- Forensic analysis
- Usage tracking and billing
- Debugging and troubleshooting

### Audit Log Format

MinIO audit logs are JSON-formatted records containing:

```json
{
  "version": "1",
  "deploymentid": "deployment-id",
  "time": "2024-11-16T10:30:00.000Z",
  "trigger": "incoming",
  "api": {
    "name": "PutObject",
    "bucket": "my-bucket",
    "object": "path/to/object.txt",
    "status": "OK",
    "statusCode": 200,
    "timeToFirstByte": "5ms",
    "timeToResponse": "10ms"
  },
  "remotehost": "192.168.1.100",
  "requestID": "request-id-123",
  "userAgent": "aws-sdk-java/2.20.0",
  "requestHeader": {
    "x-amz-metadata-tenant-id": "tenant-123"
  },
  "responseHeader": {
    "x-amz-version-id": "version-id-456"
  },
  "requestClaims": {
    "sub": "user-id",
    "aud": "audience"
  },
  "tags": {
    "tenant": "tenant-123"
  }
}
```

### Enabling Audit Logging

**Environment Variables**:

```bash
# Enable audit logging to webhook
export MINIO_AUDIT_WEBHOOK_ENABLE_target1="on"
export MINIO_AUDIT_WEBHOOK_ENDPOINT_target1="https://audit-collector.example.com/webhook"
export MINIO_AUDIT_WEBHOOK_AUTH_TOKEN_target1="Bearer secret-token"

# Enable audit logging to Kafka
export MINIO_AUDIT_KAFKA_ENABLE_target1="on"
export MINIO_AUDIT_KAFKA_BROKERS_target1="kafka1:9092,kafka2:9092"
export MINIO_AUDIT_KAFKA_TOPIC_target1="minio-audit-logs"

# Start MinIO
minio server /data
```

**Using mc admin config**:

```bash
# Configure webhook target
mc admin config set myminio audit_webhook:target1 \
  endpoint="https://audit-collector.example.com/webhook" \
  auth_token="Bearer secret-token"

# Configure Kafka target
mc admin config set myminio audit_kafka:target1 \
  brokers="kafka1:9092,kafka2:9092" \
  topic="minio-audit-logs"

# Restart MinIO to apply changes
mc admin service restart myminio
```

### Audit Log Targets

MinIO supports multiple audit log targets:

1. **Webhook**: HTTP/HTTPS endpoint
2. **Kafka**: Apache Kafka topic
3. **Elasticsearch**: Direct to Elasticsearch
4. **PostgreSQL**: Database storage
5. **MySQL**: Database storage

### Webhook Audit Target

```kotlin
import io.ktor.server.application.*
import io.ktor.server.engine.*
import io.ktor.server.netty.*
import io.ktor.server.request.*
import io.ktor.server.response.*
import io.ktor.server.routing.*
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

@Serializable
data class MinIOAuditLog(
    val version: String,
    val deploymentid: String,
    val time: String,
    val trigger: String,
    val api: ApiInfo,
    val remotehost: String,
    val requestID: String,
    val userAgent: String,
    val requestHeader: Map<String, String>? = null,
    val responseHeader: Map<String, String>? = null,
    val tags: Map<String, String>? = null
)

@Serializable
data class ApiInfo(
    val name: String,
    val bucket: String? = null,
    val `object`: String? = null,
    val status: String,
    val statusCode: Int,
    val timeToFirstByte: String? = null,
    val timeToResponse: String? = null
)

fun main() {
    embeddedServer(Netty, port = 8080) {
        routing {
            post("/webhook") {
                val authHeader = call.request.header("Authorization")
                if (authHeader != "Bearer secret-token") {
                    call.respond(HttpStatusCode.Unauthorized)
                    return@post
                }
                
                val body = call.receiveText()
                val auditLog = Json.decodeFromString<MinIOAuditLog>(body)
                
                // Process audit log
                processAuditLog(auditLog)
                
                call.respond(HttpStatusCode.OK)
            }
        }
    }.start(wait = true)
}

fun processAuditLog(log: MinIOAuditLog) {
    // Store in database, send to SIEM, etc.
    println("Audit Log: ${log.api.name} on ${log.api.bucket}/${log.api.`object`}")
    
    // Example: Alert on failed operations
    if (log.api.status != "OK") {
        alertSecurityTeam(log)
    }
    
    // Example: Track tenant usage
    log.tags?.get("tenant")?.let { tenantId ->
        trackTenantUsage(tenantId, log)
    }
}

fun alertSecurityTeam(log: MinIOAuditLog) {
    println("ALERT: Failed operation - ${log.api.name} from ${log.remotehost}")
}

fun trackTenantUsage(tenantId: String, log: MinIOAuditLog) {
    println("Usage: Tenant $tenantId performed ${log.api.name}")
}
```

### Kafka Audit Consumer

```kotlin
import org.apache.kafka.clients.consumer.ConsumerConfig
import org.apache.kafka.clients.consumer.KafkaConsumer
import org.apache.kafka.common.serialization.StringDeserializer
import java.time.Duration
import java.util.Properties

class MinIOAuditConsumer(
    private val bootstrapServers: String,
    private val topic: String,
    private val groupId: String
) {
    
    private val consumer: KafkaConsumer<String, String>
    
    init {
        val props = Properties().apply {
            put(ConsumerConfig.BOOTSTRAP_SERVERS_CONFIG, bootstrapServers)
            put(ConsumerConfig.GROUP_ID_CONFIG, groupId)
            put(ConsumerConfig.KEY_DESERIALIZER_CLASS_CONFIG, StringDeserializer::class.java.name)
            put(ConsumerConfig.VALUE_DESERIALIZER_CLASS_CONFIG, StringDeserializer::class.java.name)
            put(ConsumerConfig.AUTO_OFFSET_RESET_CONFIG, "earliest")
        }
        
        consumer = KafkaConsumer(props)
        consumer.subscribe(listOf(topic))
    }
    
    fun start() {
        while (true) {
            val records = consumer.poll(Duration.ofMillis(100))
            
            records.forEach { record ->
                val auditLog = Json.decodeFromString<MinIOAuditLog>(record.value())
                processAuditLog(auditLog)
            }
        }
    }
    
    fun close() {
        consumer.close()
    }
}

// Usage
fun main() {
    val consumer = MinIOAuditConsumer(
        bootstrapServers = "kafka1:9092,kafka2:9092",
        topic = "minio-audit-logs",
        groupId = "audit-processor"
    )
    
    consumer.start()
}
```

### Audit Log Analysis

```kotlin
class AuditLogAnalyzer {
    
    fun analyzeSecurityEvents(logs: List<MinIOAuditLog>): SecurityReport {
        val failedLogins = logs.count { it.api.name == "AssumeRole" && it.api.status != "OK" }
        val unauthorizedAccess = logs.count { it.api.statusCode == 403 }
        val suspiciousIPs = findSuspiciousIPs(logs)
        
        return SecurityReport(
            failedLogins = failedLogins,
            unauthorizedAccess = unauthorizedAccess,
            suspiciousIPs = suspiciousIPs
        )
    }
    
    fun generateUsageReport(logs: List<MinIOAuditLog>): UsageReport {
        val operationCounts = logs.groupingBy { it.api.name }.eachCount()
        val bandwidthByTenant = calculateBandwidthByTenant(logs)
        val topUsers = findTopUsers(logs)
        
        return UsageReport(
            operationCounts = operationCounts,
            bandwidthByTenant = bandwidthByTenant,
            topUsers = topUsers
        )
    }
    
    private fun findSuspiciousIPs(logs: List<MinIOAuditLog>): List<String> {
        return logs
            .groupBy { it.remotehost }
            .filter { (_, events) ->
                val failureRate = events.count { it.api.status != "OK" }.toDouble() / events.size
                failureRate > 0.5 // More than 50% failures
            }
            .keys
            .toList()
    }
    
    private fun calculateBandwidthByTenant(logs: List<MinIOAuditLog>): Map<String, Long> {
        // Simplified example
        return emptyMap()
    }
    
    private fun findTopUsers(logs: List<MinIOAuditLog>): List<String> {
        return logs
            .mapNotNull { it.requestClaims?.get("sub") }
            .groupingBy { it }
            .eachCount()
            .entries
            .sortedByDescending { it.value }
            .take(10)
            .map { it.key }
    }
}

data class SecurityReport(
    val failedLogins: Int,
    val unauthorizedAccess: Int,
    val suspiciousIPs: List<String>
)

data class UsageReport(
    val operationCounts: Map<String, Int>,
    val bandwidthByTenant: Map<String, Long>,
    val topUsers: List<String>
)
```

## Lifecycle Management

### Purpose

Lifecycle policies automate:

- **Expiration**: Automatically delete objects after a specified time
- **Transition**: Move objects to different storage tiers
- **Version cleanup**: Delete old object versions
- **Incomplete multipart upload cleanup**: Remove abandoned uploads

### Lifecycle Rule Structure

```xml
<LifecycleConfiguration>
  <Rule>
    <ID>rule-id</ID>
    <Status>Enabled</Status>
    <Filter>
      <Prefix>logs/</Prefix>
    </Filter>
    <Expiration>
      <Days>90</Days>
    </Expiration>
  </Rule>
</LifecycleConfiguration>
```

### Creating Lifecycle Rules

**Using MinIO Client (mc)**:

```bash
# Expire objects after 90 days
mc ilm add --expiry-days 90 myminio/my-bucket

# Expire objects with specific prefix
mc ilm add --prefix "logs/" --expiry-days 30 myminio/my-bucket

# Expire non-current versions after 7 days
mc ilm add --noncurrent-expiry-days 7 myminio/my-bucket

# Clean up incomplete multipart uploads after 7 days
mc ilm add --incomplete-upload-expiry-days 7 myminio/my-bucket

# List lifecycle rules
mc ilm ls myminio/my-bucket

# Remove lifecycle rule
mc ilm rm --id "rule-id" myminio/my-bucket
```

**Using Kotlin**:

```kotlin
import software.amazon.awssdk.services.s3.S3Client
import software.amazon.awssdk.services.s3.model.*

fun setExpirationRule(
    s3Client: S3Client,
    bucketName: String,
    ruleId: String,
    prefix: String,
    expirationDays: Int
) {
    val filter = LifecycleRuleFilter.builder()
        .prefix(prefix)
        .build()
    
    val expiration = LifecycleExpiration.builder()
        .days(expirationDays)
        .build()
    
    val rule = LifecycleRule.builder()
        .id(ruleId)
        .status(ExpirationStatus.ENABLED)
        .filter(filter)
        .expiration(expiration)
        .build()
    
    val lifecycleConfiguration = BucketLifecycleConfiguration.builder()
        .rules(rule)
        .build()
    
    val request = PutBucketLifecycleConfigurationRequest.builder()
        .bucket(bucketName)
        .lifecycleConfiguration(lifecycleConfiguration)
        .build()
    
    s3Client.putBucketLifecycleConfiguration(request)
    println("Lifecycle rule created: $ruleId")
}
```

### Common Lifecycle Patterns

**1. Log Retention (30 days)**:

```kotlin
fun setLogRetentionPolicy(s3Client: S3Client, bucketName: String) {
    setExpirationRule(
        s3Client,
        bucketName,
        ruleId = "delete-old-logs",
        prefix = "logs/",
        expirationDays = 30
    )
}
```

**2. Temporary Files (7 days)**:

```kotlin
fun setTempFilePolicy(s3Client: S3Client, bucketName: String) {
    setExpirationRule(
        s3Client,
        bucketName,
        ruleId = "delete-temp-files",
        prefix = "temp/",
        expirationDays = 7
    )
}
```

**3. Version Cleanup**:

```kotlin
fun setVersionCleanupPolicy(
    s3Client: S3Client,
    bucketName: String,
    noncurrentDays: Int
) {
    val noncurrentVersionExpiration = NoncurrentVersionExpiration.builder()
        .noncurrentDays(noncurrentDays)
        .build()
    
    val rule = LifecycleRule.builder()
        .id("delete-old-versions")
        .status(ExpirationStatus.ENABLED)
        .noncurrentVersionExpiration(noncurrentVersionExpiration)
        .build()
    
    val lifecycleConfiguration = BucketLifecycleConfiguration.builder()
        .rules(rule)
        .build()
    
    val request = PutBucketLifecycleConfigurationRequest.builder()
        .bucket(bucketName)
        .lifecycleConfiguration(lifecycleConfiguration)
        .build()
    
    s3Client.putBucketLifecycleConfiguration(request)
}
```

**4. Multipart Upload Cleanup**:

```kotlin
fun setMultipartCleanupPolicy(
    s3Client: S3Client,
    bucketName: String,
    daysAfterInitiation: Int
) {
    val abortIncompleteMultipartUpload = AbortIncompleteMultipartUpload.builder()
        .daysAfterInitiation(daysAfterInitiation)
        .build()
    
    val rule = LifecycleRule.builder()
        .id("cleanup-incomplete-uploads")
        .status(ExpirationStatus.ENABLED)
        .abortIncompleteMultipartUpload(abortIncompleteMultipartUpload)
        .build()
    
    val lifecycleConfiguration = BucketLifecycleConfiguration.builder()
        .rules(rule)
        .build()
    
    val request = PutBucketLifecycleConfigurationRequest.builder()
        .bucket(bucketName)
        .lifecycleConfiguration(lifecycleConfiguration)
        .build()
    
    s3Client.putBucketLifecycleConfiguration(request)
}
```

### Multi-Tenant Lifecycle Management

```kotlin
class TenantLifecycleManager(private val s3Client: S3Client) {
    
    fun setTenantLifecyclePolicy(
        tenantId: String,
        retentionDays: Int,
        versionRetentionDays: Int
    ) {
        val bucketName = "tenant-$tenantId"
        
        val rules = listOf(
            // Delete current versions after retention period
            LifecycleRule.builder()
                .id("tenant-$tenantId-expiration")
                .status(ExpirationStatus.ENABLED)
                .expiration(
                    LifecycleExpiration.builder()
                        .days(retentionDays)
                        .build()
                )
                .build(),
            
            // Delete old versions
            LifecycleRule.builder()
                .id("tenant-$tenantId-version-cleanup")
                .status(ExpirationStatus.ENABLED)
                .noncurrentVersionExpiration(
                    NoncurrentVersionExpiration.builder()
                        .noncurrentDays(versionRetentionDays)
                        .build()
                )
                .build(),
            
            // Cleanup incomplete uploads
            LifecycleRule.builder()
                .id("tenant-$tenantId-multipart-cleanup")
                .status(ExpirationStatus.ENABLED)
                .abortIncompleteMultipartUpload(
                    AbortIncompleteMultipartUpload.builder()
                        .daysAfterInitiation(7)
                        .build()
                )
                .build()
        )
        
        val lifecycleConfiguration = BucketLifecycleConfiguration.builder()
            .rules(rules)
            .build()
        
        val request = PutBucketLifecycleConfigurationRequest.builder()
            .bucket(bucketName)
            .lifecycleConfiguration(lifecycleConfiguration)
            .build()
        
        s3Client.putBucketLifecycleConfiguration(request)
        
        println("Lifecycle policy set for tenant: $tenantId")
    }
}
```

## Best Practices

### Audit Logging

1. **Enable audit logging in production**: Essential for security and compliance
2. **Use multiple targets**: Send logs to multiple destinations for redundancy
3. **Secure audit endpoints**: Use authentication and encryption
4. **Monitor audit log delivery**: Alert on failures
5. **Retain audit logs**: Follow compliance requirements (typically 1-7 years)
6. **Regular analysis**: Review logs for security incidents and anomalies
7. **Separate storage**: Store audit logs separately from application data

### Lifecycle Management

1. **Test lifecycle rules**: Verify rules in non-production first
2. **Use prefixes**: Apply different rules to different object types
3. **Monitor deletions**: Track objects deleted by lifecycle policies
4. **Version cleanup**: Always clean up old versions to control costs
5. **Multipart cleanup**: Remove incomplete uploads to free storage
6. **Document policies**: Maintain documentation of lifecycle rules
7. **Regular review**: Periodically review and update lifecycle policies

## References

- [MinIO Audit Logging Documentation](https://min.io/docs/minio/linux/operations/monitoring/audit-logging.html)
- [MinIO Lifecycle Management Documentation](https://min.io/docs/minio/linux/administration/object-management/object-lifecycle-management.html)
- [AWS S3 Lifecycle Configuration](https://docs.aws.amazon.com/AmazonS3/latest/userguide/object-lifecycle-mgmt.html)
