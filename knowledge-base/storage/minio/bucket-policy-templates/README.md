# MinIO Bucket Policy Templates

This directory contains example bucket policy templates for common use cases.

## Templates

### public-read.json

Allows anonymous read access to all objects in a bucket.

**Usage**:

```bash
# Replace BUCKET_NAME with your bucket name
sed 's/BUCKET_NAME/my-bucket/g' public-read.json > policy.json
mc anonymous set-json policy.json myminio/my-bucket
```

### readonly-user.json

Grants read-only access to a specific user.

**Usage**:

```bash
# Replace BUCKET_NAME and USERNAME
sed -e 's/BUCKET_NAME/my-bucket/g' -e 's/USERNAME/john-doe/g' readonly-user.json > policy.json
mc admin policy create myminio readonly-john policy.json
mc admin policy attach myminio readonly-john --user=john-doe
```

### readwrite-prefix.json

Grants read-write access to a specific prefix (folder) within a bucket.

**Usage**:

```bash
# Replace BUCKET_NAME, USERNAME, and PREFIX
sed -e 's/BUCKET_NAME/my-bucket/g' -e 's/USERNAME/app-user/g' -e 's/PREFIX/app-data/g' readwrite-prefix.json > policy.json
mc admin policy create myminio app-access policy.json
mc admin policy attach myminio app-access --user=app-user
```

### require-encryption.json

Denies uploads that are not encrypted with server-side encryption.

**Usage**:

```bash
# Replace BUCKET_NAME
sed 's/BUCKET_NAME/secure-bucket/g' require-encryption.json > policy.json
mc anonymous set-json policy.json myminio/secure-bucket
```

### tenant-isolation.json

Implements tenant isolation in a shared bucket using metadata-based access control.

**Usage**:

```bash
# Replace BUCKET_NAME
sed 's/BUCKET_NAME/shared-bucket/g' tenant-isolation.json > policy.json
mc anonymous set-json policy.json myminio/shared-bucket
```

## Customization

All templates use placeholder values that should be replaced:

- `BUCKET_NAME`: Your bucket name
- `USERNAME`: IAM user name
- `PREFIX`: Object key prefix (folder path)

## Best Practices

1. **Test policies in non-production first**
2. **Use least privilege principle**
3. **Document policy purpose and scope**
4. **Regular policy audits**
5. **Version control policy changes**

## References

- [MinIO IAM Documentation](https://min.io/docs/minio/linux/administration/identity-access-management.html)
- [AWS IAM Policy Reference](https://docs.aws.amazon.com/IAM/latest/UserGuide/reference_policies.html)
