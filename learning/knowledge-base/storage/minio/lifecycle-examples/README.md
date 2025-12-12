# MinIO Lifecycle Policy Examples

This directory contains example lifecycle policy configurations for common use cases.

## Examples

### delete-old-logs.json

Automatically deletes log files older than 30 days.

**Usage**:

```bash
mc ilm import myminio/my-bucket < delete-old-logs.json
```

### cleanup-temp-files.json

Deletes temporary files after 7 days.

**Usage**:

```bash
mc ilm import myminio/my-bucket < cleanup-temp-files.json
```

### delete-old-versions.json

Removes non-current object versions after 30 days.

**Usage**:

```bash
mc ilm import myminio/my-bucket < delete-old-versions.json
```

### cleanup-multipart-uploads.json

Aborts incomplete multipart uploads after 7 days.

**Usage**:

```bash
mc ilm import myminio/my-bucket < cleanup-multipart-uploads.json
```

## Applying Lifecycle Policies

### Using mc ilm command

```bash
# Add expiration rule
mc ilm add --expiry-days 90 myminio/my-bucket

# Add rule with prefix
mc ilm add --prefix "logs/" --expiry-days 30 myminio/my-bucket

# List rules
mc ilm ls myminio/my-bucket

# Remove rule
mc ilm rm --id "rule-id" myminio/my-bucket

# Export rules
mc ilm export myminio/my-bucket > lifecycle.json

# Import rules
mc ilm import myminio/my-bucket < lifecycle.json
```

### Using AWS SDK (Kotlin)

```kotlin
import software.amazon.awssdk.services.s3.S3Client
import software.amazon.awssdk.services.s3.model.*

fun setLifecyclePolicy(s3Client: S3Client, bucketName: String) {
    val rule = LifecycleRule.builder()
        .id("delete-old-logs")
        .status(ExpirationStatus.ENABLED)
        .filter(LifecycleRuleFilter.builder().prefix("logs/").build())
        .expiration(LifecycleExpiration.builder().days(30).build())
        .build()
    
    val config = BucketLifecycleConfiguration.builder()
        .rules(rule)
        .build()
    
    val request = PutBucketLifecycleConfigurationRequest.builder()
        .bucket(bucketName)
        .lifecycleConfiguration(config)
        .build()
    
    s3Client.putBucketLifecycleConfiguration(request)
}
```

## Best Practices

1. **Test in non-production first**: Verify lifecycle rules before applying to production
2. **Monitor deletions**: Track objects deleted by lifecycle policies
3. **Document retention requirements**: Align with business and compliance needs
4. **Use prefixes**: Apply different rules to different object types
5. **Clean up versions**: Always include version cleanup rules
6. **Multipart cleanup**: Remove incomplete uploads to free storage

## References

- [MinIO Lifecycle Management Documentation](https://min.io/docs/minio/linux/administration/object-management/object-lifecycle-management.html)
- [AWS S3 Lifecycle Configuration](https://docs.aws.amazon.com/AmazonS3/latest/userguide/object-lifecycle-mgmt.html)
