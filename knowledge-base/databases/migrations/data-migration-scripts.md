# Data Migration Scripts Best Practices

## Overview

Data migration scripts handle the movement and transformation of data during schema changes. Unlike schema migrations that define structure, data migrations transform existing data to match new schemas. Effective data migration scripts are idempotent, performant, and safe.

## Core Principles

1. **Idempotency**: Scripts can be run multiple times safely
2. **Atomicity**: Changes are all-or-nothing (use transactions)
3. **Reversibility**: Can be rolled back if needed
4. **Performance**: Minimize locks and resource usage
5. **Observability**: Log progress and provide visibility
6. **Safety**: Validate data before and after migration

## Script Structure

### Basic Template

```sql
-- V2__migrate_user_emails.sql
-- Purpose: Migrate email data from old column to new column
-- Author: dev-team
-- Date: 2024-11-16

BEGIN;

-- 1. Validate preconditions
DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name = 'users' AND column_name = 'email'
    ) THEN
        RAISE EXCEPTION 'Source column email does not exist';
    END IF;
    
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name = 'users' AND column_name = 'email_new'
    ) THEN
        RAISE EXCEPTION 'Target column email_new does not exist';
    END IF;
END $$;

-- 2. Log migration start
INSERT INTO migration_log (migration_name, status, started_at)
VALUES ('V2__migrate_user_emails', 'STARTED', NOW());

-- 3. Perform migration
UPDATE users 
SET email_new = email 
WHERE email_new IS NULL;

-- 4. Validate results
DO $$
DECLARE
    unmigrated_count INT;
BEGIN
    SELECT COUNT(*) INTO unmigrated_count 
    FROM users 
    WHERE email IS NOT NULL AND email_new IS NULL;
    
    IF unmigrated_count > 0 THEN
        RAISE EXCEPTION 'Migration incomplete: % rows not migrated', unmigrated_count;
    END IF;
END $$;

-- 5. Log migration completion
UPDATE migration_log 
SET status = 'COMPLETED', completed_at = NOW()
WHERE migration_name = 'V2__migrate_user_emails';

COMMIT;
```

## Batching Strategies

### Batch Update Pattern

For large tables, update in batches to avoid locking:

```sql
-- V2__migrate_large_table_batched.sql
-- Migrate 10,000 rows at a time

DO $$
DECLARE
    batch_size INT := 10000;
    total_updated INT := 0;
    batch_count INT := 0;
BEGIN
    LOOP
        UPDATE users 
        SET email_new = email 
        WHERE email_new IS NULL 
        LIMIT batch_size;
        
        GET DIAGNOSTICS total_updated = ROW_COUNT;
        
        IF total_updated = 0 THEN
            EXIT;
        END IF;
        
        batch_count := batch_count + 1;
        RAISE NOTICE 'Batch %: Updated % rows', batch_count, total_updated;
        
        -- Small delay between batches to reduce load
        PERFORM pg_sleep(0.1);
    END LOOP;
    
    RAISE NOTICE 'Migration complete: % batches, % total rows', batch_count, batch_count * batch_size;
END $$;
```

### Cursor-Based Batching

```sql
-- V2__migrate_with_cursor.sql
-- Use cursor for complex transformations

DO $$
DECLARE
    user_record RECORD;
    batch_size INT := 1000;
    batch_count INT := 0;
    total_count INT := 0;
    user_cursor CURSOR FOR 
        SELECT id, email FROM users WHERE email_new IS NULL;
BEGIN
    OPEN user_cursor;
    
    LOOP
        FETCH NEXT batch_size FROM user_cursor INTO user_record;
        EXIT WHEN NOT FOUND;
        
        UPDATE users 
        SET email_new = user_record.email 
        WHERE id = user_record.id;
        
        total_count := total_count + 1;
        
        IF total_count % batch_size = 0 THEN
            batch_count := batch_count + 1;
            RAISE NOTICE 'Processed batch %: % rows', batch_count, total_count;
            COMMIT;
            BEGIN;
        END IF;
    END LOOP;
    
    CLOSE user_cursor;
    COMMIT;
END $$;
```

## Data Transformation Patterns

### Type Conversion

```sql
-- V2__convert_age_to_integer.sql
-- Convert age from string to integer

UPDATE users 
SET age_new = CAST(age_string AS INTEGER)
WHERE age_new IS NULL 
  AND age_string ~ '^\d+$';  -- Only valid numbers

-- Log conversion errors
INSERT INTO migration_errors (table_name, column_name, row_id, error_message)
SELECT 'users', 'age', id, 'Invalid age format: ' || age_string
FROM users
WHERE age_new IS NULL 
  AND age_string IS NOT NULL
  AND age_string !~ '^\d+$';
```

### JSON Transformation

```sql
-- V2__migrate_to_jsonb.sql
-- Transform relational data to JSONB

UPDATE users 
SET metadata_new = jsonb_build_object(
    'firstName', first_name,
    'lastName', last_name,
    'phone', phone_number,
    'address', jsonb_build_object(
        'street', street,
        'city', city,
        'state', state,
        'zip', zip_code
    )
)
WHERE metadata_new IS NULL;
```

### Conditional Migration

```sql
-- V2__migrate_with_conditions.sql
-- Different logic based on data values

UPDATE users 
SET status_new = CASE 
    WHEN status_old = 'A' THEN 'active'
    WHEN status_old = 'I' THEN 'inactive'
    WHEN status_old = 'S' THEN 'suspended'
    ELSE 'unknown'
END
WHERE status_new IS NULL;
```

### Aggregation Migration

```sql
-- V2__migrate_aggregated_data.sql
-- Aggregate data from multiple rows

INSERT INTO user_statistics (user_id, total_orders, total_spent, last_order_date)
SELECT 
    u.id,
    COUNT(o.id) as total_orders,
    COALESCE(SUM(o.amount), 0) as total_spent,
    MAX(o.created_at) as last_order_date
FROM users u
LEFT JOIN orders o ON u.id = o.user_id
GROUP BY u.id
ON CONFLICT (user_id) DO UPDATE SET
    total_orders = EXCLUDED.total_orders,
    total_spent = EXCLUDED.total_spent,
    last_order_date = EXCLUDED.last_order_date;
```

## Validation Patterns

### Pre-Migration Validation

```sql
-- V2__validate_before_migration.sql
-- Ensure data is ready for migration

DO $$
DECLARE
    null_count INT;
    invalid_count INT;
BEGIN
    -- Check for NULL values
    SELECT COUNT(*) INTO null_count 
    FROM users WHERE email IS NULL;
    
    IF null_count > 0 THEN
        RAISE EXCEPTION 'Cannot migrate: % rows have NULL email', null_count;
    END IF;
    
    -- Check for invalid formats
    SELECT COUNT(*) INTO invalid_count 
    FROM users WHERE email !~ '^[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Z|a-z]{2,}$';
    
    IF invalid_count > 0 THEN
        RAISE WARNING 'Warning: % rows have invalid email format', invalid_count;
    END IF;
    
    RAISE NOTICE 'Pre-migration validation passed';
END $$;
```

### Post-Migration Validation

```sql
-- V2__validate_after_migration.sql
-- Verify migration completed successfully

DO $$
DECLARE
    source_count INT;
    target_count INT;
    mismatch_count INT;
BEGIN
    -- Count source and target
    SELECT COUNT(*) INTO source_count FROM users WHERE email IS NOT NULL;
    SELECT COUNT(*) INTO target_count FROM users WHERE email_new IS NOT NULL;
    
    IF source_count != target_count THEN
        RAISE EXCEPTION 'Migration incomplete: % source vs % target', source_count, target_count;
    END IF;
    
    -- Check for data mismatches
    SELECT COUNT(*) INTO mismatch_count 
    FROM users 
    WHERE email IS NOT NULL 
      AND email_new IS NOT NULL 
      AND email != email_new;
    
    IF mismatch_count > 0 THEN
        RAISE EXCEPTION 'Data mismatch detected in % rows', mismatch_count;
    END IF;
    
    RAISE NOTICE 'Post-migration validation passed: % rows migrated', target_count;
END $$;
```

### Data Consistency Checks

```sql
-- V2__check_data_consistency.sql
-- Verify referential integrity after migration

DO $$
DECLARE
    orphaned_count INT;
BEGIN
    -- Check for orphaned foreign keys
    SELECT COUNT(*) INTO orphaned_count 
    FROM orders o
    WHERE NOT EXISTS (SELECT 1 FROM users u WHERE u.id = o.user_id);
    
    IF orphaned_count > 0 THEN
        RAISE EXCEPTION 'Found % orphaned orders', orphaned_count;
    END IF;
    
    RAISE NOTICE 'Data consistency check passed';
END $$;
```

## Performance Optimization

### Index Management

```sql
-- V2__migrate_with_index_management.sql
-- Disable indexes during migration for performance

-- Disable indexes
ALTER TABLE users DISABLE TRIGGER ALL;

-- Perform migration
UPDATE users 
SET email_new = email 
WHERE email_new IS NULL;

-- Re-enable indexes and rebuild
ALTER TABLE users ENABLE TRIGGER ALL;
REINDEX TABLE users;
```

### Parallel Processing

```sql
-- V2__migrate_parallel.sql
-- Use parallel workers for large migrations

SET max_parallel_workers_per_gather = 4;

UPDATE users 
SET email_new = email 
WHERE email_new IS NULL;

RESET max_parallel_workers_per_gather;
```

### Query Optimization

```sql
-- V2__migrate_optimized.sql
-- Use efficient query patterns

-- Instead of:
-- UPDATE users SET email_new = email WHERE email_new IS NULL;

-- Use:
UPDATE users 
SET email_new = email 
WHERE email_new IS NULL 
  AND email IS NOT NULL
USING (
    SELECT id FROM users 
    WHERE email_new IS NULL 
    ORDER BY id 
    LIMIT 10000
) AS batch
WHERE users.id = batch.id;
```

## Kotlin-Based Data Migration

### Spring Boot Data Migration Service

```kotlin
// DataMigrationService.kt
@Service
class DataMigrationService(
    private val jdbcTemplate: JdbcTemplate,
    private val transactionTemplate: TransactionTemplate
) {
    
    fun migrateUserEmails(batchSize: Int = 10000) {
        var offset = 0
        var totalMigrated = 0
        
        while (true) {
            val migrated = transactionTemplate.execute {
                jdbcTemplate.update(
                    """
                    UPDATE users 
                    SET email_new = email 
                    WHERE email_new IS NULL 
                    LIMIT ?
                    """,
                    batchSize
                )
            } ?: 0
            
            if (migrated == 0) break
            
            totalMigrated += migrated
            logger.info("Migrated $migrated rows (total: $totalMigrated)")
            
            Thread.sleep(100)  // Reduce load
        }
        
        logger.info("Migration complete: $totalMigrated rows")
    }
    
    fun validateMigration(): Boolean {
        val sourceCount = jdbcTemplate.queryForObject(
            "SELECT COUNT(*) FROM users WHERE email IS NOT NULL",
            Int::class.java
        ) ?: 0
        
        val targetCount = jdbcTemplate.queryForObject(
            "SELECT COUNT(*) FROM users WHERE email_new IS NOT NULL",
            Int::class.java
        ) ?: 0
        
        return sourceCount == targetCount
    }
}
```

### Batch Processing with Spring Batch

```kotlin
// DataMigrationBatchConfiguration.kt
@Configuration
class DataMigrationBatchConfiguration(
    private val jobBuilderFactory: JobBuilderFactory,
    private val stepBuilderFactory: StepBuilderFactory,
    private val dataSource: DataSource
) {
    
    @Bean
    fun migrateUserEmailsJob(): Job {
        return jobBuilderFactory.get("migrateUserEmailsJob")
            .start(migrateUserEmailsStep())
            .build()
    }
    
    @Bean
    fun migrateUserEmailsStep(): Step {
        return stepBuilderFactory.get("migrateUserEmailsStep")
            .chunk<UserEmail, UserEmail>(1000)
            .reader(userEmailReader())
            .processor(userEmailProcessor())
            .writer(userEmailWriter())
            .build()
    }
    
    @Bean
    fun userEmailReader(): JdbcPagingItemReader<UserEmail> {
        val reader = JdbcPagingItemReader<UserEmail>()
        reader.setDataSource(dataSource)
        reader.setPageSize(1000)
        reader.setRowMapper { rs, _ ->
            UserEmail(
                id = rs.getString("id"),
                email = rs.getString("email")
            )
        }
        
        val query = SqlPagingQueryProviderFactoryBean()
        query.setDataSource(dataSource)
        query.setSelectClause("SELECT id, email")
        query.setFromClause("FROM users")
        query.setWhereClause("WHERE email_new IS NULL")
        query.setSortKey("id")
        
        reader.setQueryProvider(query.`object`)
        return reader
    }
    
    @Bean
    fun userEmailProcessor(): ItemProcessor<UserEmail, UserEmail> {
        return ItemProcessor { item ->
            item.emailNew = item.email
            item
        }
    }
    
    @Bean
    fun userEmailWriter(): JdbcBatchItemWriter<UserEmail> {
        val writer = JdbcBatchItemWriter<UserEmail>()
        writer.setDataSource(dataSource)
        writer.setSql(
            "UPDATE users SET email_new = ? WHERE id = ?"
        )
        writer.setItemPreparedStatementSetter { item, ps ->
            ps.setString(1, item.emailNew)
            ps.setString(2, item.id)
        }
        return writer
    }
}

data class UserEmail(
    val id: String,
    val email: String,
    var emailNew: String? = null
)
```

## Error Handling

### Graceful Error Handling

```sql
-- V2__migrate_with_error_handling.sql
-- Continue migration even if some rows fail

DO $$
DECLARE
    error_count INT := 0;
BEGIN
    FOR user_record IN 
        SELECT id, email FROM users WHERE email_new IS NULL
    LOOP
        BEGIN
            UPDATE users 
            SET email_new = user_record.email 
            WHERE id = user_record.id;
        EXCEPTION WHEN OTHERS THEN
            error_count := error_count + 1;
            INSERT INTO migration_errors (table_name, row_id, error_message)
            VALUES ('users', user_record.id, SQLERRM);
        END;
    END LOOP;
    
    RAISE NOTICE 'Migration complete with % errors', error_count;
END $$;
```

## Monitoring and Logging

### Migration Progress Tracking

```kotlin
// MigrationProgressService.kt
@Service
class MigrationProgressService(
    private val jdbcTemplate: JdbcTemplate
) {
    
    fun trackProgress(tableName: String, targetColumn: String) {
        val totalRows = jdbcTemplate.queryForObject(
            "SELECT COUNT(*) FROM $tableName",
            Int::class.java
        ) ?: 0
        
        val migratedRows = jdbcTemplate.queryForObject(
            "SELECT COUNT(*) FROM $tableName WHERE $targetColumn IS NOT NULL",
            Int::class.java
        ) ?: 0
        
        val percentage = (migratedRows.toDouble() / totalRows) * 100
        
        logger.info(
            "Migration progress: $migratedRows/$totalRows rows (${"%.2f".format(percentage)}%)"
        )
    }
}
```

## Best Practices Summary

1. **Test First**: Test migration scripts in staging environment
2. **Batch Updates**: Use batching for large tables to avoid locks
3. **Validate Data**: Validate before and after migration
4. **Log Progress**: Log migration progress for visibility
5. **Handle Errors**: Gracefully handle errors and continue
6. **Optimize Performance**: Disable indexes, use parallel processing
7. **Idempotent Scripts**: Scripts should be safe to run multiple times
8. **Document Changes**: Document why data transformation is needed
9. **Rollback Plan**: Always have a rollback strategy
10. **Monitor Resources**: Monitor CPU, memory, and disk during migration

## References

- [PostgreSQL Data Migration](https://www.postgresql.org/docs/current/sql-update.html)
- [Spring Batch Documentation](https://spring.io/projects/spring-batch)
- [Database Refactoring](https://databaserefactoring.com/)
