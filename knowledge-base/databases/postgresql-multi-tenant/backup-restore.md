# Tenant-Aware Backup and Restore Procedures

## Overview

Multi-tenant applications require specialized backup and restore strategies to handle individual tenant data, ensure compliance, and enable selective recovery. This guide covers backup strategies for both schema-per-tenant and RLS architectures.

## Backup Strategies

### Full Platform Backup

- Backs up entire database including all tenants
- Simplest approach
- Longest backup/restore time
- Used for disaster recovery

### Per-Tenant Backup

- Backs up individual tenant data
- Enables selective restore
- Required for tenant migration
- Supports compliance requirements (data portability)

### Incremental Backup

- Only backs up changes since last backup
- Faster and more storage-efficient
- Requires base backup + increments

## Schema-Per-Tenant Backups

### Backup Single Tenant Schema

```bash
#!/bin/bash
# backup-tenant.sh

TENANT_ID=$1
SCHEMA_NAME="tenant_${TENANT_ID//-/_}"
BACKUP_DIR="/backups/tenants"
TIMESTAMP=$(date +%Y%m%d_%H%M%S)
BACKUP_FILE="${BACKUP_DIR}/${TENANT_ID}_${TIMESTAMP}.dump"

# Create backup directory
mkdir -p $BACKUP_DIR

# Backup tenant schema using pg_dump
pg_dump \
  --host=localhost \
  --port=5432 \
  --username=postgres \
  --format=custom \
  --schema=$SCHEMA_NAME \
  --file=$BACKUP_FILE \
  myapp

# Compress backup
gzip $BACKUP_FILE

echo "Backup completed: ${BACKUP_FILE}.gz"
```

### Kotlin Service for Tenant Backup

```kotlin
// TenantBackupService.kt
@Service
class TenantBackupService(
    @Value("\${backup.directory}") private val backupDirectory: String,
    @Value("\${database.host}") private val dbHost: String,
    @Value("\${database.port}") private val dbPort: Int,
    @Value("\${database.name}") private val dbName: String
) {
    
    fun backupTenant(tenantId: UUID): BackupResult {
        val schemaName = "tenant_${tenantId.toString().replace("-", "_")}"
        val timestamp = Instant.now().toString().replace(":", "-")
        val backupFile = File("$backupDirectory/${tenantId}_$timestamp.dump")
        
        try {
            // Ensure backup directory exists
            File(backupDirectory).mkdirs()
            
            // Execute pg_dump
            val process = ProcessBuilder(
                "pg_dump",
                "--host=$dbHost",
                "--port=$dbPort",
                "--username=postgres",
                "--format=custom",
                "--schema=$schemaName",
                "--file=${backupFile.absolutePath}",
                dbName
            ).redirectErrorStream(true)
             .start()
            
            val exitCode = process.waitFor(5, TimeUnit.MINUTES)
            
            if (!exitCode || process.exitValue() != 0) {
                val error = process.inputStream.bufferedReader().readText()
                throw BackupException("Backup failed: $error")
            }
            
            // Compress backup
            compressFile(backupFile)
            
            val compressedFile = File("${backupFile.absolutePath}.gz")
            
            return BackupResult(
                tenantId = tenantId,
                backupFile = compressedFile.absolutePath,
                size = compressedFile.length(),
                timestamp = Instant.now()
            )
            
        } catch (e: Exception) {
            logger.error("Failed to backup tenant {}", tenantId, e)
            throw BackupException("Backup failed: ${e.message}", e)
        }
    }
    
    private fun compressFile(file: File) {
        val gzipFile = File("${file.absolutePath}.gz")
        
        FileInputStream(file).use { fis ->
            GZIPOutputStream(FileOutputStream(gzipFile)).use { gzos ->
                fis.copyTo(gzos)
            }
        }
        
        // Delete uncompressed file
        file.delete()
    }
}
```

### Restore Tenant Schema

```kotlin
// TenantRestoreService.kt
@Service
class TenantRestoreService(
    @Value("\${database.host}") private val dbHost: String,
    @Value("\${database.port}") private val dbPort: Int,
    @Value("\${database.name}") private val dbName: String,
    private val jdbcTemplate: JdbcTemplate
) {
    
    fun restoreTenant(tenantId: UUID, backupFile: File): RestoreResult {
        val schemaName = "tenant_${tenantId.toString().replace("-", "_")}"
        
        try {
            // Decompress if needed
            val dumpFile = if (backupFile.name.endsWith(".gz")) {
                decompressFile(backupFile)
            } else {
                backupFile
            }
            
            // Drop existing schema (if exists)
            jdbcTemplate.execute("DROP SCHEMA IF EXISTS $schemaName CASCADE")
            
            // Create new schema
            jdbcTemplate.execute("CREATE SCHEMA $schemaName")
            
            // Restore using pg_restore
            val process = ProcessBuilder(
                "pg_restore",
                "--host=$dbHost",
                "--port=$dbPort",
                "--username=postgres",
                "--schema=$schemaName",
                "--dbname=$dbName",
                dumpFile.absolutePath
            ).redirectErrorStream(true)
             .start()
            
            val exitCode = process.waitFor(10, TimeUnit.MINUTES)
            
            if (!exitCode || process.exitValue() != 0) {
                val error = process.inputStream.bufferedReader().readText()
                throw RestoreException("Restore failed: $error")
            }
            
            // Grant permissions
            grantSchemaPermissions(schemaName)
            
            return RestoreResult(
                tenantId = tenantId,
                schemaName = schemaName,
                timestamp = Instant.now()
            )
            
        } catch (e: Exception) {
            logger.error("Failed to restore tenant {}", tenantId, e)
            throw RestoreException("Restore failed: ${e.message}", e)
        }
    }
    
    private fun decompressFile(gzipFile: File): File {
        val outputFile = File(gzipFile.absolutePath.removeSuffix(".gz"))
        
        GZIPInputStream(FileInputStream(gzipFile)).use { gzis ->
            FileOutputStream(outputFile).use { fos ->
                gzis.copyTo(fos)
            }
        }
        
        return outputFile
    }
    
    private fun grantSchemaPermissions(schemaName: String) {
        jdbcTemplate.execute("""
            GRANT USAGE ON SCHEMA $schemaName TO app_user;
            GRANT ALL PRIVILEGES ON ALL TABLES IN SCHEMA $schemaName TO app_user;
            GRANT ALL PRIVILEGES ON ALL SEQUENCES IN SCHEMA $schemaName TO app_user;
        """.trimIndent())
    }
}
```

## RLS-Based Backups

### Backup Tenant Data with RLS

```kotlin
// RlsTenantBackupService.kt
@Service
class RlsTenantBackupService(
    private val jdbcTemplate: JdbcTemplate,
    @Value("\${backup.directory}") private val backupDirectory: String
) {
    
    fun backupTenant(tenantId: UUID): BackupResult {
        val timestamp = Instant.now().toString().replace(":", "-")
        val backupFile = File("$backupDirectory/${tenantId}_$timestamp.sql")
        
        try {
            File(backupDirectory).mkdirs()
            
            // Get all tables
            val tables = getTables()
            
            FileWriter(backupFile).use { writer ->
                // Write header
                writer.write("-- Tenant backup: $tenantId\n")
                writer.write("-- Timestamp: ${Instant.now()}\n\n")
                
                // Export each table
                tables.forEach { table ->
                    exportTable(tenantId, table, writer)
                }
            }
            
            // Compress
            compressFile(backupFile)
            
            val compressedFile = File("${backupFile.absolutePath}.gz")
            
            return BackupResult(
                tenantId = tenantId,
                backupFile = compressedFile.absolutePath,
                size = compressedFile.length(),
                timestamp = Instant.now()
            )
            
        } catch (e: Exception) {
            logger.error("Failed to backup tenant {}", tenantId, e)
            throw BackupException("Backup failed: ${e.message}", e)
        }
    }
    
    private fun getTables(): List<String> {
        return jdbcTemplate.queryForList("""
            SELECT tablename 
            FROM pg_tables 
            WHERE schemaname = 'public'
            AND tablename NOT LIKE 'flyway_%'
        """, String::class.java)
    }
    
    private fun exportTable(tenantId: UUID, table: String, writer: FileWriter) {
        writer.write("-- Table: $table\n")
        
        // Get column names
        val columns = jdbcTemplate.queryForList("""
            SELECT column_name
            FROM information_schema.columns
            WHERE table_name = ?
            ORDER BY ordinal_position
        """, String::class.java, table)
        
        // Export data
        val rows = jdbcTemplate.queryForList("""
            SELECT * FROM $table WHERE tenant_id = ?
        """, tenantId)
        
        rows.forEach { row ->
            val values = columns.map { col ->
                val value = row[col]
                when (value) {
                    null -> "NULL"
                    is String -> "'${value.replace("'", "''")}'"
                    else -> value.toString()
                }
            }.joinToString(", ")
            
            writer.write("INSERT INTO $table (${columns.joinToString(", ")}) VALUES ($values);\n")
        }
        
        writer.write("\n")
    }
}
```

## Automated Backup Scheduling

### Scheduled Backup Job

```kotlin
// ScheduledBackupJob.kt
@Component
class ScheduledBackupJob(
    private val tenantBackupService: TenantBackupService,
    private val tenantRepository: TenantRepository,
    private val backupStorageService: BackupStorageService
) {
    
    @Scheduled(cron = "0 0 2 * * *") // Daily at 2 AM
    fun backupAllTenants() {
        val tenants = tenantRepository.findAllActive()
        
        logger.info("Starting scheduled backup for {} tenants", tenants.size)
        
        tenants.forEach { tenant ->
            try {
                // Create backup
                val result = tenantBackupService.backupTenant(tenant.id)
                
                // Upload to cloud storage (S3, etc.)
                backupStorageService.uploadBackup(result)
                
                // Clean up local file
                File(result.backupFile).delete()
                
                logger.info("Backed up tenant {}", tenant.id)
                
            } catch (e: Exception) {
                logger.error("Failed to backup tenant {}", tenant.id, e)
                // Continue with other tenants
            }
        }
        
        logger.info("Scheduled backup completed")
    }
}
```

### Backup Retention Policy

```kotlin
// BackupRetentionService.kt
@Service
class BackupRetentionService(
    private val backupStorageService: BackupStorageService
) {
    
    @Scheduled(cron = "0 0 3 * * *") // Daily at 3 AM
    fun enforceRetentionPolicy() {
        val policy = RetentionPolicy(
            dailyBackups = 7,    // Keep 7 daily backups
            weeklyBackups = 4,   // Keep 4 weekly backups
            monthlyBackups = 12  // Keep 12 monthly backups
        )
        
        val backups = backupStorageService.listAllBackups()
        val toDelete = calculateBackupsToDelete(backups, policy)
        
        toDelete.forEach { backup ->
            try {
                backupStorageService.deleteBackup(backup)
                logger.info("Deleted old backup: {}", backup.filename)
            } catch (e: Exception) {
                logger.error("Failed to delete backup: {}", backup.filename, e)
            }
        }
    }
    
    private fun calculateBackupsToDelete(
        backups: List<Backup>,
        policy: RetentionPolicy
    ): List<Backup> {
        val now = Instant.now()
        val toKeep = mutableSetOf<Backup>()
        
        // Keep daily backups
        backups.filter { it.timestamp.isAfter(now.minus(policy.dailyBackups.toLong(), ChronoUnit.DAYS)) }
            .forEach { toKeep.add(it) }
        
        // Keep weekly backups
        backups.filter { it.timestamp.isAfter(now.minus(policy.weeklyBackups.toLong(), ChronoUnit.WEEKS)) }
            .groupBy { it.timestamp.truncatedTo(ChronoUnit.DAYS).atZone(ZoneId.systemDefault()).dayOfWeek }
            .values
            .forEach { weekBackups -> toKeep.add(weekBackups.maxByOrNull { it.timestamp }!!) }
        
        // Keep monthly backups
        backups.filter { it.timestamp.isAfter(now.minus(policy.monthlyBackups.toLong(), ChronoUnit.DAYS.multipliedBy(30))) }
            .groupBy { it.timestamp.atZone(ZoneId.systemDefault()).month }
            .values
            .forEach { monthBackups -> toKeep.add(monthBackups.maxByOrNull { it.timestamp }!!) }
        
        return backups.filterNot { toKeep.contains(it) }
    }
}
```

## Cloud Storage Integration

### S3 Backup Storage

```kotlin
// S3BackupStorageService.kt
@Service
class S3BackupStorageService(
    private val s3Client: S3Client,
    @Value("\${backup.s3.bucket}") private val bucketName: String
) {
    
    fun uploadBackup(backup: BackupResult) {
        val key = "backups/${backup.tenantId}/${File(backup.backupFile).name}"
        
        val putRequest = PutObjectRequest.builder()
            .bucket(bucketName)
            .key(key)
            .storageClass(StorageClass.STANDARD_IA) // Infrequent Access
            .build()
        
        s3Client.putObject(putRequest, RequestBody.fromFile(File(backup.backupFile)))
        
        logger.info("Uploaded backup to S3: {}", key)
    }
    
    fun downloadBackup(tenantId: UUID, filename: String): File {
        val key = "backups/$tenantId/$filename"
        val localFile = File.createTempFile("backup_", ".dump.gz")
        
        val getRequest = GetObjectRequest.builder()
            .bucket(bucketName)
            .key(key)
            .build()
        
        s3Client.getObject(getRequest, localFile.toPath())
        
        return localFile
    }
    
    fun listBackups(tenantId: UUID): List<String> {
        val prefix = "backups/$tenantId/"
        
        val listRequest = ListObjectsV2Request.builder()
            .bucket(bucketName)
            .prefix(prefix)
            .build()
        
        return s3Client.listObjectsV2(listRequest)
            .contents()
            .map { it.key().removePrefix(prefix) }
    }
}
```

## Point-in-Time Recovery (PITR)

### Enable WAL Archiving

```ini
# postgresql.conf
wal_level = replica
archive_mode = on
archive_command = 'cp %p /var/lib/postgresql/wal_archive/%f'
```

### Continuous Archiving with pgBackRest

```bash
# Install pgBackRest
sudo apt-get install pgbackrest

# Configure pgBackRest
cat > /etc/pgbackrest/pgbackrest.conf << EOF
[global]
repo1-path=/var/lib/pgbackrest
repo1-retention-full=7

[myapp]
pg1-path=/var/lib/postgresql/16/main
EOF

# Create full backup
pgbackrest --stanza=myapp backup --type=full

# Create incremental backup
pgbackrest --stanza=myapp backup --type=incr
```

## Backup Verification

### Verify Backup Integrity

```kotlin
@Service
class BackupVerificationService(
    private val tenantRestoreService: TenantRestoreService,
    private val jdbcTemplate: JdbcTemplate
) {
    
    fun verifyBackup(backup: BackupResult): VerificationResult {
        val testTenantId = UUID.randomUUID()
        val testSchemaName = "test_${testTenantId.toString().replace("-", "_")}"
        
        try {
            // Restore to test schema
            tenantRestoreService.restoreTenant(testTenantId, File(backup.backupFile))
            
            // Verify data integrity
            val tableCount = jdbcTemplate.queryForObject(
                "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema = ?",
                Int::class.java,
                testSchemaName
            )
            
            val rowCount = jdbcTemplate.queryForObject(
                "SELECT COUNT(*) FROM $testSchemaName.users",
                Int::class.java
            )
            
            // Clean up test schema
            jdbcTemplate.execute("DROP SCHEMA $testSchemaName CASCADE")
            
            return VerificationResult(
                success = true,
                tableCount = tableCount!!,
                rowCount = rowCount!!
            )
            
        } catch (e: Exception) {
            logger.error("Backup verification failed", e)
            return VerificationResult(
                success = false,
                error = e.message
            )
        }
    }
}
```

## Best Practices

1. **Automate Backups**: Schedule regular automated backups
2. **Test Restores**: Regularly test backup restoration
3. **Encrypt Backups**: Encrypt backups at rest and in transit
4. **Offsite Storage**: Store backups in different region/cloud
5. **Retention Policy**: Implement and enforce retention policies
6. **Monitor Backups**: Alert on backup failures
7. **Document Procedures**: Maintain runbooks for restore procedures
8. **Verify Integrity**: Regularly verify backup integrity
9. **Separate Credentials**: Use separate credentials for backups
10. **Compliance**: Ensure backups meet regulatory requirements

## References

- [PostgreSQL Backup Documentation](https://www.postgresql.org/docs/16/backup.html)
- [pgBackRest Documentation](https://pgbackrest.org/)
- [AWS RDS Backup Best Practices](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/CHAP_CommonTasks.BackupRestore.html)
