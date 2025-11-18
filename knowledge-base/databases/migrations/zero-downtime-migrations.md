# Zero-Downtime Database Migrations

## Overview

Zero-downtime migrations enable database schema changes without interrupting service availability. This is critical for production systems where downtime directly impacts revenue and user experience. Zero-downtime migrations require careful planning, coordination between database and application changes, and often involve temporary schema duplication.

## Core Principles

1. **Backward Compatibility**: New code must work with old schema; old code must work with new schema
2. **Gradual Transition**: Changes happen in phases, not atomically
3. **Rollback Capability**: Always maintain ability to rollback to previous state
4. **Monitoring**: Continuous monitoring during and after migration
5. **Testing**: Thorough testing in staging before production deployment

## Expand-Contract Pattern

The expand-contract pattern is the foundation of zero-downtime migrations. It separates schema changes into three phases:

### Phase 1: Expand (Add New Schema Elements)

Add new columns, tables, or indexes without removing old ones. Both old and new elements coexist.

```sql
-- V1__expand_add_new_column.sql
ALTER TABLE users ADD COLUMN email_new VARCHAR(255);
ALTER TABLE users ADD COLUMN status_new VARCHAR(20) DEFAULT 'active';

-- Create index on new column
CREATE INDEX idx_users_email_new ON users(email_new);
```

**Application Code** (Phase 1):

```kotlin
// Write to both old and new columns
@Entity
class User {
    @Column(name = "email")
    var email: String? = null
    
    @Column(name = "email_new")
    var emailNew: String? = null
    
    fun setEmail(value: String) {
        this.email = value
        this.emailNew = value  // Write to both
    }
}

// Read from new column (with fallback to old)
fun getEmail(): String? {
    return emailNew ?: email
}
```

### Phase 2: Migrate (Copy Data)

Copy data from old schema elements to new ones. This can be done gradually or in batches.

```sql
-- V2__migrate_data.sql
-- Batch update to avoid locking entire table
UPDATE users 
SET email_new = email 
WHERE email_new IS NULL 
LIMIT 10000;

-- Run multiple times until all data migrated
-- Or use a background job for large tables
```

**Background Job** (for large tables):

```kotlin
@Component
class DataMigrationJob(
    private val jdbcTemplate: JdbcTemplate
) {
    
    @Scheduled(fixedDelay = 5000)  // Run every 5 seconds
    fun migrateUserEmails() {
        val updated = jdbcTemplate.update(
            """
            UPDATE users 
            SET email_new = email 
            WHERE email_new IS NULL 
            LIMIT 1000
            """
        )
        
        if (updated > 0) {
            logger.info("Migrated $updated user emails")
        }
    }
}
```

### Phase 3: Contract (Remove Old Schema Elements)

After all data is migrated and application is using new schema, remove old elements.

```sql
-- V3__contract_remove_old_column.sql
-- Drop old column
ALTER TABLE users DROP COLUMN email;

-- Rename new column to original name
ALTER TABLE users RENAME COLUMN email_new TO email;

-- Drop old index
DROP INDEX idx_users_email_old;
```

**Application Code** (Phase 3):

```kotlin
// Remove dual-write logic
@Entity
class User {
    @Column(name = "email")
    var email: String? = null
    
    fun setEmail(value: String) {
        this.email = value  // Only write to new column
    }
}
```

## Deployment Timeline

### Timeline for Expand-Contract Pattern

```
Day 1 (Expand Phase):
  - Deploy V1 migration (add new columns)
  - Deploy application code (dual-write)
  - Monitor for issues

Day 2-3 (Migrate Phase):
  - Run data migration job
  - Monitor migration progress
  - Verify data consistency

Day 4 (Contract Phase):
  - Deploy V2 migration (remove old columns)
  - Deploy application code (single-write)
  - Monitor for issues
```

## Blue-Green Database Deployment

For larger schema changes, use blue-green deployment with separate database instances.

### Setup

```
Blue Database (Current):
  - Running production schema
  - Serving all traffic

Green Database (New):
  - Running new schema
  - Receiving replicated data
  - Not serving traffic yet
```

### Process

```kotlin
// BlueGreenMigrationService.kt
@Service
class BlueGreenMigrationService(
    private val blueDataSource: DataSource,
    private val greenDataSource: DataSource,
    private val loadBalancer: LoadBalancer
) {
    
    fun startBlueGreenMigration() {
        // 1. Prepare green database
        prepareGreenDatabase()
        
        // 2. Start replication from blue to green
        startReplication()
        
        // 3. Monitor replication lag
        monitorReplicationLag()
        
        // 4. Run smoke tests on green
        runSmokeTests()
        
        // 5. Switch traffic to green
        switchTraffic()
        
        // 6. Monitor green database
        monitorGreenDatabase()
    }
    
    private fun prepareGreenDatabase() {
        // Apply new schema to green database
        val flyway = Flyway.configure()
            .dataSource(greenDataSource)
            .locations("classpath:db/migration")
            .load()
        flyway.migrate()
    }
    
    private fun startReplication() {
        // Set up logical replication from blue to green
        blueDataSource.connection.use { connection ->
            connection.createStatement().use { statement ->
                statement.execute(
                    """
                    CREATE PUBLICATION blue_to_green FOR ALL TABLES;
                    """
                )
            }
        }
    }
    
    private fun monitorReplicationLag() {
        // Monitor replication lag until it's acceptable
        while (true) {
            val lag = getReplicationLag()
            if (lag < 1000) {  // Less than 1 second
                break
            }
            Thread.sleep(1000)
        }
    }
    
    private fun runSmokeTests() {
        // Run critical tests against green database
        val testResults = smokeTestRunner.runTests(greenDataSource)
        if (!testResults.allPassed) {
            throw MigrationException("Smoke tests failed on green database")
        }
    }
    
    private fun switchTraffic() {
        // Atomically switch load balancer to green
        loadBalancer.switchTarget("green")
        logger.info("Traffic switched to green database")
    }
    
    private fun monitorGreenDatabase() {
        // Monitor for issues after switch
        val healthCheck = HealthCheckService(greenDataSource)
        healthCheck.startContinuousMonitoring()
    }
}
```

## Specific Migration Patterns

### Adding a Column

```sql
-- V1__add_column.sql (Expand)
ALTER TABLE users ADD COLUMN phone_number VARCHAR(20);

-- V2__migrate_phone_data.sql (Migrate)
UPDATE users SET phone_number = '0000000000' WHERE phone_number IS NULL;

-- V3__drop_old_phone.sql (Contract)
-- If replacing old column, drop it here
ALTER TABLE users DROP COLUMN phone_old;
```

### Renaming a Column

```sql
-- V1__rename_column_expand.sql (Expand)
ALTER TABLE users ADD COLUMN email_address VARCHAR(255);

-- V2__rename_column_migrate.sql (Migrate)
UPDATE users SET email_address = email WHERE email_address IS NULL;

-- V3__rename_column_contract.sql (Contract)
ALTER TABLE users DROP COLUMN email;
ALTER TABLE users RENAME COLUMN email_address TO email;
```

### Changing Column Type

```sql
-- V1__change_type_expand.sql (Expand)
ALTER TABLE users ADD COLUMN age_new INTEGER;

-- V2__change_type_migrate.sql (Migrate)
UPDATE users SET age_new = CAST(age_string AS INTEGER) WHERE age_new IS NULL;

-- V3__change_type_contract.sql (Contract)
ALTER TABLE users DROP COLUMN age_string;
ALTER TABLE users RENAME COLUMN age_new TO age;
```

### Adding a NOT NULL Column

```sql
-- V1__add_not_null_expand.sql (Expand)
-- Add as nullable first
ALTER TABLE users ADD COLUMN role VARCHAR(50);

-- V2__add_not_null_migrate.sql (Migrate)
-- Populate with default value
UPDATE users SET role = 'user' WHERE role IS NULL;

-- V3__add_not_null_contract.sql (Contract)
-- Add NOT NULL constraint
ALTER TABLE users ALTER COLUMN role SET NOT NULL;
```

### Creating an Index

```sql
-- V1__create_index.sql (Expand)
-- Create index concurrently to avoid locking
CREATE INDEX CONCURRENTLY idx_users_email ON users(email);

-- No migrate phase needed

-- V3__verify_index.sql (Contract)
-- Verify index exists and is valid
SELECT * FROM pg_stat_user_indexes WHERE indexrelname = 'idx_users_email';
```

## Handling Large Tables

For tables with millions of rows, use batching to avoid locks:

```kotlin
// LargeTableMigrationService.kt
@Service
class LargeTableMigrationService(
    private val jdbcTemplate: JdbcTemplate
) {
    
    fun migrateInBatches(
        tableName: String,
        batchSize: Int = 10000,
        delayMs: Long = 1000
    ) {
        var offset = 0
        var totalMigrated = 0
        
        while (true) {
            val updated = jdbcTemplate.update(
                """
                UPDATE $tableName 
                SET new_column = old_column 
                WHERE new_column IS NULL 
                LIMIT ?
                """,
                batchSize
            )
            
            if (updated == 0) {
                break
            }
            
            totalMigrated += updated
            logger.info("Migrated $totalMigrated rows from $tableName")
            
            // Delay between batches to reduce load
            Thread.sleep(delayMs)
        }
    }
}
```

## Monitoring During Migration

### Health Checks

```kotlin
// MigrationHealthCheck.kt
@Component
class MigrationHealthCheck(
    private val dataSource: DataSource
) : HealthIndicator {
    
    override fun health(): Health {
        return try {
            dataSource.connection.use { connection ->
                val statement = connection.createStatement()
                val resultSet = statement.executeQuery("SELECT 1")
                
                if (resultSet.next()) {
                    Health.up()
                        .withDetail("database", "connected")
                        .build()
                } else {
                    Health.down().build()
                }
            }
        } catch (e: Exception) {
            Health.down().withException(e).build()
        }
    }
}
```

### Replication Lag Monitoring

```kotlin
// ReplicationLagMonitor.kt
@Component
class ReplicationLagMonitor(
    private val dataSource: DataSource
) {
    
    @Scheduled(fixedDelay = 5000)
    fun monitorLag() {
        dataSource.connection.use { connection ->
            val statement = connection.createStatement()
            val resultSet = statement.executeQuery(
                """
                SELECT EXTRACT(EPOCH FROM (NOW() - pg_last_xact_replay_timestamp())) as lag_seconds
                """
            )
            
            if (resultSet.next()) {
                val lagSeconds = resultSet.getDouble("lag_seconds")
                if (lagSeconds > 10) {
                    logger.warn("High replication lag: ${lagSeconds}s")
                }
            }
        }
    }
}
```

### Query Performance Monitoring

```kotlin
// QueryPerformanceMonitor.kt
@Component
class QueryPerformanceMonitor(
    private val dataSource: DataSource
) {
    
    fun getSlowQueries(): List<SlowQuery> {
        return dataSource.connection.use { connection ->
            val statement = connection.createStatement()
            val resultSet = statement.executeQuery(
                """
                SELECT query, calls, mean_exec_time, max_exec_time
                FROM pg_stat_statements
                WHERE mean_exec_time > 1000  -- Queries taking > 1 second
                ORDER BY mean_exec_time DESC
                LIMIT 10
                """
            )
            
            val queries = mutableListOf<SlowQuery>()
            while (resultSet.next()) {
                queries.add(
                    SlowQuery(
                        query = resultSet.getString("query"),
                        calls = resultSet.getLong("calls"),
                        meanExecTime = resultSet.getDouble("mean_exec_time"),
                        maxExecTime = resultSet.getDouble("max_exec_time")
                    )
                )
            }
            queries
        }
    }
}

data class SlowQuery(
    val query: String,
    val calls: Long,
    val meanExecTime: Double,
    val maxExecTime: Double
)
```

## Rollback Procedures

### Rollback During Expand Phase

```sql
-- Simply drop the new columns
ALTER TABLE users DROP COLUMN email_new;
ALTER TABLE users DROP COLUMN status_new;
```

### Rollback During Migrate Phase

```sql
-- Stop migration job
-- Truncate new column
UPDATE users SET email_new = NULL;
-- Continue with old column
```

### Rollback During Contract Phase

```sql
-- Recreate old column from new column
ALTER TABLE users ADD COLUMN email_old VARCHAR(255);
UPDATE users SET email_old = email;
-- Revert application code to use old column
```

## Best Practices Summary

1. **Always Test in Staging**: Test the entire migration process in staging first
2. **Plan Rollback**: Have a clear rollback plan before starting
3. **Use Expand-Contract**: For most schema changes, use this pattern
4. **Batch Large Updates**: Avoid locking entire tables with large updates
5. **Monitor Continuously**: Watch metrics during and after migration
6. **Coordinate Deploys**: Coordinate database and application deployments
7. **Use Feature Flags**: Control feature rollout independently of deployment
8. **Document Changes**: Document why changes were made and how to rollback
9. **Communicate**: Notify team of migration timeline and potential issues
10. **Verify Data**: Verify data consistency after migration completes

## References

- [Expand-Contract Pattern](https://martinfowler.com/bliki/ExpandContractPattern.html)
- [Zero-Downtime Deployments](https://www.liquibase.com/blog/blue-green-deployments-liquibase)
- [PostgreSQL Zero-Downtime Migrations](https://wiki.postgresql.org/wiki/Replication,_Clustering,_and_Connection_Pooling)
- [Database Refactoring](https://databaserefactoring.com/)
