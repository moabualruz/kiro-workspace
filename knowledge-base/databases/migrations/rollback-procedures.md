# Database Migration Rollback Procedures

## Overview

Rollback procedures are critical safety mechanisms that enable teams to quickly revert database schema changes if issues arise. A well-planned rollback strategy minimizes downtime, prevents data loss, and provides confidence when deploying migrations to production.

## Rollback Planning

### Before Every Migration

1. **Identify Rollback Strategy**: Determine how to undo the change
2. **Test Rollback**: Always test rollback in staging environment
3. **Document Procedure**: Write clear rollback steps
4. **Estimate Time**: Calculate how long rollback will take
5. **Prepare Backups**: Ensure backups exist before migration
6. **Notify Team**: Inform team of rollback plan and triggers

### Rollback Decision Criteria

Rollback should be triggered if:

- **Data Corruption**: Detected data inconsistencies or corruption
- **Performance Degradation**: Queries significantly slower than baseline
- **Application Errors**: Unexpected errors in application logs
- **Replication Lag**: Excessive replication lag in multi-node setup
- **Resource Exhaustion**: CPU, memory, or disk usage exceeds thresholds
- **Timeout Issues**: Queries timing out that previously succeeded

## Flyway Rollback

### Undo Migrations (Enterprise Feature)

Flyway Enterprise supports undo migrations:

```sql
-- V1__create_users.sql
CREATE TABLE users (
    id UUID PRIMARY KEY,
    email VARCHAR(255) NOT NULL UNIQUE
);

-- U1__create_users.sql (Undo migration)
DROP TABLE users;
```

### Manual Rollback with Flyway

For Flyway Community, manually create rollback scripts:

```kotlin
// FlywayRollbackService.kt
@Service
class FlywayRollbackService(
    private val dataSource: DataSource
) {
    
    fun rollbackToVersion(version: String) {
        dataSource.connection.use { connection ->
            val statement = connection.createStatement()
            
            // Get all migrations after target version
            val resultSet = statement.executeQuery(
                """
                SELECT version, description FROM flyway_schema_history
                WHERE version > '$version'
                ORDER BY version DESC
                """
            )
            
            val migrationsToRollback = mutableListOf<String>()
            while (resultSet.next()) {
                migrationsToRollback.add(resultSet.getString("description"))
            }
            
            // Execute rollback scripts in reverse order
            for (migration in migrationsToRollback) {
                val rollbackScript = loadRollbackScript(migration)
                statement.execute(rollbackScript)
                logger.info("Rolled back: $migration")
            }
        }
    }
    
    private fun loadRollbackScript(migrationName: String): String {
        // Load corresponding rollback script
        val resource = ClassPathResource("db/rollback/$migrationName.sql")
        return resource.inputStream.bufferedReader().readText()
    }
}
```

### Flyway Baseline Rollback

If migration fails during baseline:

```kotlin
// FlywayBaselineRollback.kt
@Service
class FlywayBaselineRollback(
    private val dataSource: DataSource
) {
    
    fun rollbackBaseline() {
        dataSource.connection.use { connection ->
            val statement = connection.createStatement()
            
            // Drop flyway schema history table
            statement.execute("DROP TABLE IF EXISTS flyway_schema_history")
            
            // Drop all objects created by failed migration
            statement.execute("DROP SCHEMA IF EXISTS public CASCADE")
            statement.execute("CREATE SCHEMA public")
            
            logger.info("Baseline rolled back successfully")
        }
    }
}
```

## Liquibase Rollback

### Rollback Commands

```bash
# Rollback last changeset
liquibase rollback-one-changeset

# Rollback to specific tag
liquibase rollback --tag=v1.0

# Rollback N changesets
liquibase rollback-count --count=3

# Rollback to date
liquibase rollback-to-date --date=2024-01-01

# Preview rollback SQL
liquibase rollback-sql --tag=v1.0
```

### Programmatic Rollback

```kotlin
// LiquibaseRollbackService.kt
@Service
class LiquibaseRollbackService(
    private val dataSource: DataSource
) {
    
    fun rollbackToTag(tag: String) {
        val liquibase = Liquibase(
            "db/changelog/db.changelog-master.yaml",
            ClassPathResource("db/changelog/"),
            dataSource
        )
        
        try {
            liquibase.rollback(tag, "")
            logger.info("Rolled back to tag: $tag")
        } catch (e: Exception) {
            logger.error("Rollback failed", e)
            throw RollbackException("Failed to rollback to $tag", e)
        }
    }
    
    fun rollbackCount(count: Int) {
        val liquibase = Liquibase(
            "db/changelog/db.changelog-master.yaml",
            ClassPathResource("db/changelog/"),
            dataSource
        )
        
        try {
            liquibase.rollback(count, "")
            logger.info("Rolled back $count changesets")
        } catch (e: Exception) {
            logger.error("Rollback failed", e)
            throw RollbackException("Failed to rollback $count changesets", e)
        }
    }
}
```

### Liquibase Rollback Safety

```yaml
databaseChangeLog:
  - changeSet:
      id: 1
      author: dev-team
      failOnError: true  # Stop on error
      changes:
        - createTable:
            tableName: users
      rollback:
        - dropTable:
            tableName: users
```

## Expand-Contract Rollback

### Rollback During Expand Phase

```sql
-- V1__expand_add_column.sql (Original)
ALTER TABLE users ADD COLUMN email_new VARCHAR(255);

-- Rollback: Drop new column
ALTER TABLE users DROP COLUMN email_new;
```

### Rollback During Migrate Phase

```sql
-- V2__migrate_data.sql (Original)
UPDATE users SET email_new = email WHERE email_new IS NULL;

-- Rollback: Truncate new column
UPDATE users SET email_new = NULL;
-- Application continues using old column
```

### Rollback During Contract Phase

```sql
-- V3__contract_remove_old.sql (Original)
ALTER TABLE users DROP COLUMN email;
ALTER TABLE users RENAME COLUMN email_new TO email;

-- Rollback: Recreate old column
ALTER TABLE users ADD COLUMN email_old VARCHAR(255);
UPDATE users SET email_old = email;
-- Revert application to use old column
```

## Backup and Restore

### Pre-Migration Backup

```kotlin
// BackupService.kt
@Service
class BackupService(
    private val dataSource: DataSource
) {
    
    fun createPreMigrationBackup(backupName: String): String {
        val timestamp = LocalDateTime.now().format(DateTimeFormatter.ofPattern("yyyyMMdd_HHmmss"))
        val backupFile = "backups/pre_migration_${backupName}_$timestamp.sql"
        
        // Use pg_dump for PostgreSQL
        val process = ProcessBuilder(
            "pg_dump",
            "-h", "localhost",
            "-U", "postgres",
            "-d", "mydb",
            "-f", backupFile
        ).start()
        
        val exitCode = process.waitFor()
        if (exitCode != 0) {
            throw BackupException("Backup failed with exit code $exitCode")
        }
        
        logger.info("Backup created: $backupFile")
        return backupFile
    }
    
    fun restoreFromBackup(backupFile: String) {
        // Use psql to restore
        val process = ProcessBuilder(
            "psql",
            "-h", "localhost",
            "-U", "postgres",
            "-d", "mydb",
            "-f", backupFile
        ).start()
        
        val exitCode = process.waitFor()
        if (exitCode != 0) {
            throw RestoreException("Restore failed with exit code $exitCode")
        }
        
        logger.info("Database restored from: $backupFile")
    }
}
```

### Point-in-Time Recovery

```kotlin
// PointInTimeRecoveryService.kt
@Service
class PointInTimeRecoveryService(
    private val dataSource: DataSource
) {
    
    fun recoverToTimestamp(timestamp: LocalDateTime) {
        // PostgreSQL PITR using WAL archives
        val process = ProcessBuilder(
            "pg_basebackup",
            "-h", "localhost",
            "-U", "postgres",
            "-D", "/var/lib/postgresql/recovery",
            "-Fp",
            "-Xs",
            "-P"
        ).start()
        
        process.waitFor()
        
        // Configure recovery.conf for PITR
        val recoveryConf = """
            restore_command = 'cp /var/lib/postgresql/wal_archive/%f %p'
            recovery_target_timeline = 'latest'
            recovery_target_time = '${timestamp.format(DateTimeFormatter.ISO_DATE_TIME)}'
            recovery_target_inclusive = true
        """.trimIndent()
        
        File("/var/lib/postgresql/recovery/recovery.conf").writeText(recoveryConf)
        
        logger.info("Recovery configured to: $timestamp")
    }
}
```

## Automated Rollback

### Health-Based Rollback

```kotlin
// AutomaticRollbackService.kt
@Service
class AutomaticRollbackService(
    private val healthIndicator: HealthIndicator,
    private val rollbackService: RollbackService,
    private val alertService: AlertService
) {
    
    @Scheduled(fixedDelay = 10000)  // Check every 10 seconds
    fun monitorAndRollback() {
        val health = healthIndicator.health()
        
        if (health.status == Status.DOWN) {
            logger.error("Health check failed, initiating rollback")
            
            try {
                rollbackService.rollbackLastMigration()
                alertService.sendAlert("Automatic rollback completed")
            } catch (e: Exception) {
                alertService.sendAlert("Automatic rollback FAILED: ${e.message}")
                logger.error("Rollback failed", e)
            }
        }
    }
}
```

### Metric-Based Rollback

```kotlin
// MetricBasedRollbackService.kt
@Service
class MetricBasedRollbackService(
    private val metricsRegistry: MeterRegistry,
    private val rollbackService: RollbackService,
    private val alertService: AlertService
) {
    
    @Scheduled(fixedDelay = 5000)
    fun monitorMetrics() {
        val errorRate = metricsRegistry.find("http.server.requests")
            .tag("status", "500")
            .timer()?.count() ?: 0
        
        val totalRequests = metricsRegistry.find("http.server.requests")
            .timer()?.count() ?: 1
        
        val errorPercentage = (errorRate.toDouble() / totalRequests) * 100
        
        if (errorPercentage > 5.0) {  // More than 5% errors
            logger.error("Error rate too high: $errorPercentage%, initiating rollback")
            
            try {
                rollbackService.rollbackLastMigration()
                alertService.sendAlert("Automatic rollback due to high error rate")
            } catch (e: Exception) {
                alertService.sendAlert("Automatic rollback FAILED: ${e.message}")
            }
        }
    }
}
```

## Rollback Communication

### Rollback Notification Template

```kotlin
// RollbackNotificationService.kt
@Service
class RollbackNotificationService(
    private val emailService: EmailService,
    private val slackService: SlackService
) {
    
    fun notifyRollback(migration: Migration, reason: String) {
        val message = """
            MIGRATION ROLLBACK NOTIFICATION
            
            Migration: ${migration.name}
            Version: ${migration.version}
            Reason: $reason
            Timestamp: ${LocalDateTime.now()}
            
            Actions Taken:
            - Database rolled back to previous state
            - Application restarted with previous version
            - Monitoring enabled for anomalies
            
            Next Steps:
            - Investigate root cause
            - Fix issues in development
            - Test thoroughly before redeployment
            
            Contact: DevOps Team
        """.trimIndent()
        
        emailService.send(
            to = "devops@company.com",
            subject = "ALERT: Migration Rollback - ${migration.name}",
            body = message
        )
        
        slackService.sendMessage(
            channel = "#deployments",
            message = ":warning: Migration rollback: ${migration.name} - $reason"
        )
    }
}
```

## Rollback Testing

### Test Rollback in Staging

```kotlin
// RollbackTestService.kt
@Service
class RollbackTestService(
    private val stagingDataSource: DataSource,
    private val migrationService: MigrationService,
    private val rollbackService: RollbackService
) {
    
    fun testRollback(migrationVersion: String) {
        logger.info("Starting rollback test for version: $migrationVersion")
        
        // 1. Get baseline data
        val baselineData = captureData()
        
        // 2. Apply migration
        migrationService.applyMigration(migrationVersion)
        val migratedData = captureData()
        
        // 3. Verify migration applied
        assert(migratedData != baselineData) { "Migration did not change data" }
        
        // 4. Rollback migration
        rollbackService.rollback(migrationVersion)
        val rolledBackData = captureData()
        
        // 5. Verify rollback successful
        assert(rolledBackData == baselineData) { "Rollback did not restore data" }
        
        logger.info("Rollback test PASSED for version: $migrationVersion")
    }
    
    private fun captureData(): Map<String, Any> {
        // Capture current database state
        return stagingDataSource.connection.use { connection ->
            val statement = connection.createStatement()
            val resultSet = statement.executeQuery("SELECT * FROM users")
            
            val data = mutableMapOf<String, Any>()
            while (resultSet.next()) {
                data[resultSet.getString("id")] = resultSet.getObject("*")
            }
            data
        }
    }
}
```

## Rollback Checklist

- [ ] Backup created before migration
- [ ] Rollback procedure documented
- [ ] Rollback tested in staging
- [ ] Team notified of rollback plan
- [ ] Monitoring enabled during migration
- [ ] Health checks configured
- [ ] Automatic rollback triggers defined
- [ ] Communication channels ready
- [ ] Rollback time estimated
- [ ] Post-rollback validation plan ready

## Best Practices Summary

1. **Always Plan Rollback**: Before every migration, plan how to rollback
2. **Test Rollback**: Test rollback procedure in staging environment
3. **Create Backups**: Always backup before production migrations
4. **Document Procedure**: Write clear, step-by-step rollback instructions
5. **Monitor Continuously**: Watch metrics during and after migration
6. **Set Triggers**: Define clear criteria for when to rollback
7. **Automate When Possible**: Use automated rollback for critical issues
8. **Communicate**: Notify team of rollback plan and any issues
9. **Verify Data**: Verify data consistency after rollback
10. **Post-Mortem**: Analyze what went wrong and improve process

## References

- [Flyway Undo Migrations](https://flywaydb.org/documentation/command/undo)
- [Liquibase Rollback](https://docs.liquibase.com/commands/rollback/home.html)
- [PostgreSQL Point-in-Time Recovery](https://www.postgresql.org/docs/current/continuous-archiving.html)
- [Database Refactoring Rollback](https://databaserefactoring.com/)
