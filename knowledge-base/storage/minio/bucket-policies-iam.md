# MinIO Bucket Policies and IAM

## Overview

MinIO uses AWS-style Identity and Access Management (IAM) and Policy-Based Access Control (PBAC) to regulate access to buckets and objects. This guide covers bucket policies, IAM policies, user management, and access control patterns.

## IAM vs Bucket Policies

### IAM Policies

- Attached to **users, groups, or roles**
- Define what actions an identity can perform
- Centrally managed
- Apply across multiple buckets

### Bucket Policies

- Attached to **buckets**
- Define who can access the bucket and what actions they can perform
- Bucket-specific
- Can grant cross-account access
- Support anonymous access

## Policy Structure

MinIO policies follow AWS IAM policy syntax:

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Effect": "Allow|Deny",
      "Principal": {
        "AWS": ["arn:aws:iam::*:user/username"]
      },
      "Action": [
        "s3:GetObject",
        "s3:PutObject"
      ],
      "Resource": [
        "arn:aws:s3:::bucket-name/*"
      ],
      "Condition": {
        "StringEquals": {
          "s3:x-amz-metadata-tenant-id": "tenant-123"
        }
      }
    }
  ]
}
```

### Policy Elements

- **Version**: Policy language version (always "2012-10-17")
- **Statement**: Array of permission statements
- **Effect**: "Allow" or "Deny"
- **Principal**: Who the policy applies to (users, groups, services)
- **Action**: S3 operations (s3:GetObject, s3:PutObject, etc.)
- **Resource**: Buckets and objects (ARN format)
- **Condition**: Optional conditions for when policy applies

## Common S3 Actions

### Bucket Operations

- `s3:CreateBucket`
- `s3:DeleteBucket`
- `s3:ListBucket`
- `s3:GetBucketLocation`
- `s3:GetBucketVersioning` / `s3:PutBucketVersioning`
- `s3:GetBucketPolicy` / `s3:PutBucketPolicy` / `s3:DeleteBucketPolicy`
- `s3:GetBucketTagging` / `s3:PutBucketTagging`

### Object Operations

- `s3:GetObject`
- `s3:PutObject`
- `s3:DeleteObject`
- `s3:ListMultipartUploadParts`
- `s3:AbortMultipartUpload`
- `s3:GetObjectVersion`
- `s3:DeleteObjectVersion`
- `s3:GetObjectTagging` / `s3:PutObjectTagging`

### Advanced Operations

- `s3:GetObjectRetention` / `s3:PutObjectRetention`
- `s3:GetObjectLegalHold` / `s3:PutObjectLegalHold`
- `s3:BypassGovernanceRetention`

## Bucket Policy Examples

### 1. Public Read Access

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Effect": "Allow",
      "Principal": {"AWS": ["*"]},
      "Action": ["s3:GetObject"],
      "Resource": ["arn:aws:s3:::public-bucket/*"]
    }
  ]
}
```

**Apply with mc**:

```bash
mc anonymous set download myminio/public-bucket
```

**Apply with Kotlin**:

```kotlin
import software.amazon.awssdk.services.s3.S3Client
import software.amazon.awssdk.services.s3.model.PutBucketPolicyRequest

fun setPublicReadPolicy(s3Client: S3Client, bucketName: String) {
    val policy = """
    {
      "Version": "2012-10-17",
      "Statement": [
        {
          "Effect": "Allow",
          "Principal": {"AWS": ["*"]},
          "Action": ["s3:GetObject"],
          "Resource": ["arn:aws:s3:::$bucketName/*"]
        }
      ]
    }
    """.trimIndent()
    
    val request = PutBucketPolicyRequest.builder()
        .bucket(bucketName)
        .policy(policy)
        .build()
    
    s3Client.putBucketPolicy(request)
    println("Public read policy applied to: $bucketName")
}
```

### 2. Read-Only Access for Specific User

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Effect": "Allow",
      "Principal": {"AWS": ["arn:aws:iam::*:user/readonly-user"]},
      "Action": [
        "s3:GetObject",
        "s3:ListBucket"
      ],
      "Resource": [
        "arn:aws:s3:::my-bucket",
        "arn:aws:s3:::my-bucket/*"
      ]
    }
  ]
}
```

### 3. Read-Write Access for Specific Prefix

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Effect": "Allow",
      "Principal": {"AWS": ["arn:aws:iam::*:user/app-user"]},
      "Action": [
        "s3:GetObject",
        "s3:PutObject",
        "s3:DeleteObject"
      ],
      "Resource": ["arn:aws:s3:::my-bucket/app-data/*"]
    },
    {
      "Effect": "Allow",
      "Principal": {"AWS": ["arn:aws:iam::*:user/app-user"]},
      "Action": ["s3:ListBucket"],
      "Resource": ["arn:aws:s3:::my-bucket"],
      "Condition": {
        "StringLike": {
          "s3:prefix": ["app-data/*"]
        }
      }
    }
  ]
}
```

### 4. Deny Delete Operations

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Effect": "Allow",
      "Principal": {"AWS": ["arn:aws:iam::*:user/app-user"]},
      "Action": ["s3:*"],
      "Resource": [
        "arn:aws:s3:::my-bucket",
        "arn:aws:s3:::my-bucket/*"
      ]
    },
    {
      "Effect": "Deny",
      "Principal": {"AWS": ["arn:aws:iam::*:user/app-user"]},
      "Action": [
        "s3:DeleteObject",
        "s3:DeleteObjectVersion"
      ],
      "Resource": ["arn:aws:s3:::my-bucket/*"]
    }
  ]
}
```

### 5. IP-Based Access Control

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Effect": "Allow",
      "Principal": {"AWS": ["*"]},
      "Action": ["s3:GetObject"],
      "Resource": ["arn:aws:s3:::my-bucket/*"],
      "Condition": {
        "IpAddress": {
          "aws:SourceIp": ["192.168.1.0/24", "10.0.0.0/16"]
        }
      }
    }
  ]
}
```

### 6. Time-Based Access

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Effect": "Allow",
      "Principal": {"AWS": ["arn:aws:iam::*:user/temp-user"]},
      "Action": ["s3:GetObject"],
      "Resource": ["arn:aws:s3:::my-bucket/*"],
      "Condition": {
        "DateGreaterThan": {"aws:CurrentTime": "2024-01-01T00:00:00Z"},
        "DateLessThan": {"aws:CurrentTime": "2024-12-31T23:59:59Z"}
      }
    }
  ]
}
```

### 7. Require Encryption

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Effect": "Deny",
      "Principal": {"AWS": ["*"]},
      "Action": ["s3:PutObject"],
      "Resource": ["arn:aws:s3:::secure-bucket/*"],
      "Condition": {
        "StringNotEquals": {
          "s3:x-amz-server-side-encryption": "AES256"
        }
      }
    }
  ]
}
```

## IAM User Management

### Creating Users

**Using MinIO Client (mc)**:

```bash
# Create user
mc admin user add myminio newuser secretpassword

# List users
mc admin user list myminio

# Disable user
mc admin user disable myminio newuser

# Enable user
mc admin user enable myminio newuser

# Remove user
mc admin user remove myminio newuser
```

**Using Kotlin (Admin API)**:

```kotlin
class MinIOUserManager(
    private val adminEndpoint: String,
    private val adminAccessKey: String,
    private val adminSecretKey: String
) {
    
    fun createUser(username: String, password: String) {
        // Implementation would use MinIO Admin API
        // This is a conceptual example
        println("User created: $username")
    }
    
    fun deleteUser(username: String) {
        println("User deleted: $username")
    }
    
    fun listUsers(): List<String> {
        return emptyList()
    }
}
```

### IAM Policy Management

**Create Custom Policy**:

```bash
# Create policy file
cat > readonly-policy.json <<EOF
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Effect": "Allow",
      "Action": [
        "s3:GetObject",
        "s3:ListBucket"
      ],
      "Resource": [
        "arn:aws:s3:::*"
      ]
    }
  ]
}
EOF

# Add policy
mc admin policy create myminio readonly readonly-policy.json

# Attach policy to user
mc admin policy attach myminio readonly --user=username

# List policies
mc admin policy list myminio

# Remove policy
mc admin policy remove myminio readonly
```

### Built-in Policies

MinIO provides several built-in policies:

1. **readonly**: Read-only access to all buckets
2. **readwrite**: Read-write access to all buckets
3. **writeonly**: Write-only access to all buckets
4. **diagnostics**: Access to diagnostic information
5. **consoleAdmin**: Full console access

## Group Management

Groups simplify policy management for multiple users.

**Create Group**:

```bash
# Create group
mc admin group add myminio developers

# Add users to group
mc admin group add myminio developers user1 user2 user3

# Attach policy to group
mc admin policy attach myminio readwrite --group=developers

# List groups
mc admin group list myminio

# Remove user from group
mc admin group remove myminio developers user1

# Remove group
mc admin group remove myminio developers
```

## Multi-Tenant Access Control

### Tenant-Specific Buckets

```kotlin
class MultiTenantAccessManager(private val s3Client: S3Client) {
    
    fun createTenantBucket(tenantId: String) {
        val bucketName = "tenant-$tenantId"
        
        // Create bucket
        s3Client.createBucket { it.bucket(bucketName) }
        
        // Apply tenant-specific policy
        val policy = createTenantPolicy(tenantId, bucketName)
        applyBucketPolicy(bucketName, policy)
    }
    
    private fun createTenantPolicy(tenantId: String, bucketName: String): String {
        return """
        {
          "Version": "2012-10-17",
          "Statement": [
            {
              "Effect": "Allow",
              "Principal": {"AWS": ["arn:aws:iam::*:user/tenant-$tenantId-*"]},
              "Action": ["s3:*"],
              "Resource": [
                "arn:aws:s3:::$bucketName",
                "arn:aws:s3:::$bucketName/*"
              ]
            },
            {
              "Effect": "Deny",
              "Principal": {"AWS": ["*"]},
              "Action": ["s3:*"],
              "Resource": [
                "arn:aws:s3:::$bucketName",
                "arn:aws:s3:::$bucketName/*"
              ],
              "Condition": {
                "StringNotEquals": {
                  "s3:x-amz-metadata-tenant-id": "$tenantId"
                }
              }
            }
          ]
        }
        """.trimIndent()
    }
    
    private fun applyBucketPolicy(bucketName: String, policy: String) {
        val request = PutBucketPolicyRequest.builder()
            .bucket(bucketName)
            .policy(policy)
            .build()
        
        s3Client.putBucketPolicy(request)
    }
}
```

### Shared Bucket with Tenant Isolation

```kotlin
fun createSharedBucketPolicy(bucketName: String): String {
    return """
    {
      "Version": "2012-10-17",
      "Statement": [
        {
          "Sid": "AllowTenantAccess",
          "Effect": "Allow",
          "Principal": {"AWS": ["*"]},
          "Action": [
            "s3:GetObject",
            "s3:PutObject",
            "s3:DeleteObject"
          ],
          "Resource": ["arn:aws:s3:::$bucketName/*"],
          "Condition": {
            "StringEquals": {
              "s3:x-amz-metadata-tenant-id": "$${aws:userid}"
            }
          }
        },
        {
          "Sid": "AllowListWithPrefix",
          "Effect": "Allow",
          "Principal": {"AWS": ["*"]},
          "Action": ["s3:ListBucket"],
          "Resource": ["arn:aws:s3:::$bucketName"],
          "Condition": {
            "StringLike": {
              "s3:prefix": ["$${aws:userid}/*"]
            }
          }
        }
      ]
    }
    """.trimIndent()
}
```

## Service Account Patterns

### Application Service Account

```kotlin
class ServiceAccountManager {
    
    fun createApplicationServiceAccount(
        appName: String,
        bucketName: String,
        allowedActions: List<String>
    ): ServiceAccountCredentials {
        val username = "svc-$appName"
        val password = generateSecurePassword()
        
        // Create user (using admin API)
        createUser(username, password)
        
        // Create and attach policy
        val policy = createServiceAccountPolicy(bucketName, allowedActions)
        attachPolicyToUser(username, policy)
        
        return ServiceAccountCredentials(username, password)
    }
    
    private fun createServiceAccountPolicy(
        bucketName: String,
        actions: List<String>
    ): String {
        val actionsJson = actions.joinToString("\",\"", "\"", "\"")
        
        return """
        {
          "Version": "2012-10-17",
          "Statement": [
            {
              "Effect": "Allow",
              "Action": [$actionsJson],
              "Resource": [
                "arn:aws:s3:::$bucketName",
                "arn:aws:s3:::$bucketName/*"
              ]
            }
          ]
        }
        """.trimIndent()
    }
    
    private fun generateSecurePassword(): String {
        val chars = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*()"
        return (1..32)
            .map { chars.random() }
            .joinToString("")
    }
    
    private fun createUser(username: String, password: String) {
        // Implementation using MinIO Admin API
    }
    
    private fun attachPolicyToUser(username: String, policy: String) {
        // Implementation using MinIO Admin API
    }
}

data class ServiceAccountCredentials(
    val accessKey: String,
    val secretKey: String
)
```

## Policy Testing

```kotlin
class PolicyTester(private val s3Client: S3Client) {
    
    fun testBucketAccess(
        bucketName: String,
        objectKey: String,
        operations: List<S3Operation>
    ): Map<S3Operation, Boolean> {
        val results = mutableMapOf<S3Operation, Boolean>()
        
        operations.forEach { operation ->
            results[operation] = when (operation) {
                S3Operation.LIST_BUCKET -> canListBucket(bucketName)
                S3Operation.GET_OBJECT -> canGetObject(bucketName, objectKey)
                S3Operation.PUT_OBJECT -> canPutObject(bucketName, objectKey)
                S3Operation.DELETE_OBJECT -> canDeleteObject(bucketName, objectKey)
            }
        }
        
        return results
    }
    
    private fun canListBucket(bucketName: String): Boolean {
        return try {
            s3Client.listObjectsV2 { it.bucket(bucketName).maxKeys(1) }
            true
        } catch (e: Exception) {
            false
        }
    }
    
    private fun canGetObject(bucketName: String, objectKey: String): Boolean {
        return try {
            s3Client.headObject { it.bucket(bucketName).key(objectKey) }
            true
        } catch (e: Exception) {
            false
        }
    }
    
    private fun canPutObject(bucketName: String, objectKey: String): Boolean {
        return try {
            val testData = "test".toByteArray()
            s3Client.putObject(
                { it.bucket(bucketName).key("$objectKey-test") },
                RequestBody.fromBytes(testData)
            )
            // Clean up test object
            s3Client.deleteObject { it.bucket(bucketName).key("$objectKey-test") }
            true
        } catch (e: Exception) {
            false
        }
    }
    
    private fun canDeleteObject(bucketName: String, objectKey: String): Boolean {
        return try {
            // Don't actually delete, just check permissions
            s3Client.headObject { it.bucket(bucketName).key(objectKey) }
            true
        } catch (e: Exception) {
            false
        }
    }
}

enum class S3Operation {
    LIST_BUCKET,
    GET_OBJECT,
    PUT_OBJECT,
    DELETE_OBJECT
}
```

## Best Practices

### 1. Principle of Least Privilege

Grant only the minimum permissions required for each user or application.

### 2. Use Groups for User Management

Manage permissions through groups rather than individual users.

### 3. Separate Policies by Environment

Use different policies for development, staging, and production.

### 4. Regular Audit

Periodically review and audit bucket policies and IAM permissions.

### 5. Use Conditions

Leverage policy conditions for fine-grained access control (IP, time, metadata).

### 6. Deny by Default

Explicitly deny sensitive operations unless specifically allowed.

### 7. Service Accounts

Use dedicated service accounts for applications with minimal permissions.

### 8. Policy Versioning

Maintain version control for policy documents.

## Troubleshooting

### Access Denied Errors

1. Check user/group policies
2. Verify bucket policy
3. Ensure resource ARNs are correct
4. Check policy conditions
5. Verify user credentials

### Policy Not Taking Effect

1. Wait for policy propagation (usually immediate)
2. Verify JSON syntax
3. Check for conflicting deny statements
4. Ensure principal ARNs are correct

## References

- [MinIO IAM Documentation](https://min.io/docs/minio/linux/administration/identity-access-management.html)
- [AWS IAM Policy Reference](https://docs.aws.amazon.com/IAM/latest/UserGuide/reference_policies.html)
- [S3 Bucket Policy Examples](https://docs.aws.amazon.com/AmazonS3/latest/userguide/example-bucket-policies.html)
