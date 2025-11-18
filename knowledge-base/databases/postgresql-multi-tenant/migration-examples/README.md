# Flyway Migration Examples for Multi-Tenant Schemas

## Overview

This directory contains example Flyway migrations for multi-tenant PostgreSQL databases using the schema-per-tenant pattern. These migrations are applied to each tenant schema independently.

## Migration Naming Convention

Flyway migrations follow the pattern: `V{version}__{description}.sql`

- `V1__initial_schema.sql` - Initial schema creation
- `V2__add_storage_tracking.sql` - Add storage tracking features
- `V3__add_feature_x.sql` - Add new feature

## Applying Migrations

### Single Tenant

```kotlin
val flyway = Flyway.configure()
    .dataSource(dataSource)
    .schemas("tenant_acme")
    .locations("classpath:db/migration/tenant")
    .load()

flyway.migrate()
```

### All Tenants

```kotlin
val tenants = tenantRepository.findAllActive()

tenants.forEach { tenant ->
    val schemaName = "tenant_${tenant.id.toString().replace("-", "_")}"
    
    val flyway = Flyway.configure()
        .dataSource(dataSource)
        .schemas(schemaName)
        .locations("classpath:db/migration/tenant")
        .load()
    
    flyway.migrate()
}
```

## Migration Best Practices

### 1. Never Modify Existing Migrations

Once a migration is applied to production, never modify it. Create a new migration instead.

```sql
-- ❌ BAD: Modifying V1__initial_schema.sql after deployment

-- ✅ GOOD: Create V3__fix_users_table.sql
ALTER TABLE users ADD COLUMN phone VARCHAR(20);
```

### 2. Use Transactions

Flyway wraps each migration in a transaction by default. For complex migrations, you can control this:

```sql
-- Disable automatic transaction for this migration
-- (useful for operations that can't run in a transaction)
-- Add this comment at the top of the file:
-- Flyway: no-transaction

CREATE INDEX CONCURRENTLY idx_users_email ON users(email);
```

### 3. Test Migrations

Always test migrations in a development environment first:

```kotlin
@SpringBootTest
@Testcontainers
class MigrationTest {
    
    @Container
    val postgres = PostgreSQLContainer<Nothing>("postgres:16")
    
    @Test
    fun `should apply all migrations successfully`() {
        val flyway = Flyway.configure()
            .dataSource(postgres.jdbcUrl, postgres.username, postgres.password)
            .schemas("tenant_test")
            .locations("classpath:db/migration/tenant")
            .load()
        
        val result = flyway.migrate()
        
        assertThat(result.success).isTrue()
        assertThat(result.migrationsExecuted).isGreaterThan(0)
    }
}
```

### 4. Handle Data Migrations Carefully

For large data migrations, use batching:

```sql
-- V4__backfill_full_names.sql

-- Process in batches to avoid long-running transactions
DO $$
DECLARE
    batch_size INTEGER := 1000;
    rows_updated INTEGER;
BEGIN
    LOOP
        UPDATE users
        SET full_name = CONCAT(first_name, ' ', last_name)
        WHERE full_name IS NULL
        LIMIT batch_size;
        
        GET DIAGNOSTICS rows_updated = ROW_COUNT;
        
        EXIT WHEN rows_updated = 0;
        
        -- Commit batch
        COMMIT;
        
        -- Small delay to avoid overwhelming database
        PERFORM pg_sleep(0.1);
    END LOOP;
END $$;
```

### 5. Use Idempotent Operations

Make migrations safe to run multiple times:

```sql
-- ✅ GOOD: Idempotent operations
CREATE TABLE IF NOT EXISTS new_table (...);
ALTER TABLE users ADD COLUMN IF NOT EXISTS new_column VARCHAR(255);
CREATE INDEX IF NOT EXISTS idx_name ON table(column);

-- ❌ BAD: Will fail if run twice
CREATE TABLE new_table (...);
ALTER TABLE users ADD COLUMN new_column VARCHAR(255);
```

### 6. Document Complex Migrations

Add comments explaining the purpose and any special considerations:

```sql
-- V5__optimize_orders_table.sql
-- 
-- Purpose: Optimize orders table for better query performance
-- - Add composite index for common query pattern
-- - Partition table by created_at for better data management
--
-- Impact: 
-- - Index creation may take 5-10 minutes on large tables
-- - No downtime required (CONCURRENTLY option used)
--
-- Rollback: 
-- - DROP INDEX CONCURRENTLY idx_orders_user_created;

CREATE INDEX CONCURRENTLY idx_orders_user_created 
ON orders(user_id, created_at DESC);
```

## Common Migration Patterns

### Adding a Column

```sql
-- V6__add_user_phone.sql
ALTER TABLE users ADD COLUMN phone VARCHAR(20);
CREATE INDEX idx_users_phone ON users(phone);
```

### Renaming a Column (Expand-Contract)

```sql
-- V7__rename_user_name_to_username.sql
-- Phase 1: Expand - Add new column
ALTER TABLE users ADD COLUMN username VARCHAR(255);

-- Backfill data
UPDATE users SET username = user_name WHERE username IS NULL;

-- Phase 2: Application code updated to use both columns
-- Phase 3: Contract - Remove old column (in next migration)
```

### Adding a Foreign Key

```sql
-- V8__add_user_department_fk.sql
ALTER TABLE users 
ADD COLUMN department_id UUID,
ADD CONSTRAINT fk_users_department 
    FOREIGN KEY (department_id) 
    REFERENCES departments(id);

CREATE INDEX idx_users_department_id ON users(department_id);
```

### Creating a Trigger

```sql
-- V9__add_updated_at_trigger.sql
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trigger_users_updated_at
BEFORE UPDATE ON users
FOR EACH ROW
EXECUTE FUNCTION update_updated_at_column();
```

## Troubleshooting

### Migration Failed

If a migration fails:

1. Check Flyway schema history:

```sql
SELECT * FROM flyway_schema_history ORDER BY installed_rank DESC;
```

2. Fix the issue in the migration file
3. Repair Flyway state:

```kotlin
flyway.repair()
```

4. Re-run migration:

```kotlin
flyway.migrate()
```

### Rollback a Migration

Flyway Community doesn't support automatic rollback. Manual rollback:

```sql
-- Manually undo changes
DROP TABLE IF EXISTS new_table;
ALTER TABLE users DROP COLUMN IF EXISTS new_column;

-- Update Flyway history
DELETE FROM flyway_schema_history WHERE version = '7';
```

## References

- [Flyway Documentation](https://flywaydb.org/documentation/)
- [PostgreSQL ALTER TABLE](https://www.postgresql.org/docs/16/sql-altertable.html)
- [Zero-Downtime Migrations](https://xata.io/blog/zero-downtime-schema-migrations-postgresql)
