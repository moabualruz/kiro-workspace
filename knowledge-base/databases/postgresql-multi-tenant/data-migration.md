# Tenant Data Migration Strategies

## Overview

Tenant data migrations involve moving or transforming data for individual tenants or across the entire platform. This guide covers zero-downtime migration strategies, tenant-specific migrations, and the expand-contract pattern.

## Migration Types

### 1. Schema Migrations

- Adding/removing columns
- Changing data types
- Adding indexes or constraints
- Refactoring table structures

### 2. Data Migrations

- Backfilling new columns
- Transforming existing data
- Moving data between tables
- Cleaning up invalid data

### 3. Tenant Migrations

- Moving tenant to different database
- Changing tenant isolation strategy (RLS → Schema-per-tenant)
- Migrating tenant to different region

## Zero-Downtime Migration Pattern

### Expand-Contract Pattern

The expand-contract pattern enables schema changes without downtime:

**Phase 1: Expand** - Add new structure alongside old
**Phase 2: Migrate** - Dual-write to both old and new
**Phase 3: Contract** - Remove old structure

### Example: Renaming a Column

**Current State:**

```sql
CREATE TABLE users (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    user_name VARCHAR(255) NOT NULL  -- Old column
);
```

**Phase 1: Expand** (Add new column)

```sql
-- Migration V1__add_username_column.sql
ALTER TABLE users ADD COLUMN username VARCHAR(255);

-- Backfill existing data
UPDATE users SET username = user_name WHERE username IS NULL;
```

**Phase 2: Dual-Write** (Application writes to both)

```kotlin
// Update application code to write to both columns
@Entity
@Table(name = "users")
data class User(
    @Id
    val id: UUID,
    
    @Column(name = "tenant_id")
    val tenantId: UUID,
    
    @Column(name = "user_name")  // Old column
    var userName: String,
    
    @Column(name = "username")   // New column
    var username: String
) {
    // Ensure both are kept in sync
    fun setUsername(value: String) {
        this.username = value
        this.userName = value  // Dual-write
    }
}
```

**Phase 3: Contract** (Remove old column)

```sql
-- Migration V2__remove_user_name_column.sql
-- After all applications are updated
ALTER TABLE users DROP COLUMN user_name;
```

```kotlin
// Remove old column from entity
@Entity
@Table(name = "users")
data class User(
    @Id
    val id: UUID,
    
    @Column(name = "tenant_id")
    val tenantId: UUID,
    
    @Column(name = "username")
    var username: String  // Only new column remains
)
```

## Flyway Multi-Tenant Migrations

### Schema-Per-Tenant Migrations

```kotlin
// FlywayMultiTenantMigration.kt
@Service
class FlywayMultiTenantMigration(
    private val dataSource: DataSource,
    private val tenantRepository: TenantRepository
) {
    
    fun migrateAllTenants() {
        val tenants = tenantRepository.findAllActive()
        
        tenants.forEach { tenant ->
            try {
                migrateTenant(tenant.id)
            } catch (e: Exception) {
                logger.error("Failed to migrate tenant {}", tenant.id, e)
                // Continue with other tenants
            }
        }
    }
    
    fun migrateTenant(tenantId: UUID) {
        val schemaName = "tenant_${tenantId.toString().replace("-", "_")}"
        
        val flyway = Flyway.configure()
            .dataSource(dataSource)
            .schemas(schemaName)
            .locations("classpath:db/migration/tenant")
            .table("flyway_schema_history")
            .load()
        
        val result = flyway.migrate()
        
        logger.info(
            "Migrated tenant {}: {} migrations applied",
            tenantId,
            result.migrationsExecuted
        )
    }
}
```

### Parallel Tenant Migrations

```kotlin
@Service
class ParallelTenantMigration(
    private val flywayMigration: FlywayMultiTenantMigration,
    private val tenantRepository: TenantRepository
) {
    
    private val executor = Executors.newFixedThreadPool(10)
    
    fun migrateAllTenantsParallel() {
        val tenants = tenantRepository.findAllActive()
        
        val futures = tenants.map { tenant ->
            CompletableFuture.runAsync({
                flywayMigration.migrateTenant(tenant.id)
            }, executor)
        }
        
        // Wait for all migrations to complete
        CompletableFuture.allOf(*futures.toTypedArray())
            .get(30, TimeUnit.MINUTES)
        
        logger.info("All tenant migrations completed")
    }
}
```

## Data Backfill Strategies

### Strategy 1: Batch Processing

```kotlin
@Service
class DataBackfillService(
    private val jdbcTemplate: JdbcTemplate
) {
    
    fun backfillEmailVerifiedFlag() {
        val batchSize = 1000
        var offset = 0
        var processed = 0
        
        do {
            val updated = jdbcTemplate.update("""
                UPDATE users
                SET email_verified = (email_verified_at IS NOT NULL)
                WHERE email_verified IS NULL
                LIMIT ?
            """, batchSize)
            
            processed += updated
            offset += batchSize
            
            logger.info("Backfilled {} records", processed)
            
            // Pause to avoid overwhelming database
            Thread.sleep(100)
            
        } while (updated > 0)
        
        logger.info("Backfill completed: {} total records", processed)
    }
}
```

### Strategy 2: Incremental Backfill

```kotlin
@Component
class IncrementalBackfillJob(
    private val jdbcTemplate: JdbcTemplate
) {
    
    @Scheduled(fixedRate = 60000) // Every minute
    fun backfillIncrementally() {
        val batchSize = 100
        
        val updated = jdbcTemplate.update("""
            UPDATE users
            SET full_name = CONCAT(first_name, ' ', last_name)
            WHERE full_name IS NULL
            LIMIT ?
        """, batchSize)
        
        if (updated > 0) {
            logger.info("Backfilled {} records", updated)
        }
    }
}
```

## Tenant-Specific Migrations

### Migrate Single Tenant

```kotlin
@RestController
@RequestMapping("/api/admin/tenants")
class TenantMigrationController(
    private val tenantMigrationService: TenantMigrationService
) {
    
    @PostMapping("/{tenantId}/migrate")
    @PreAuthorize("hasRole('PLATFORM_ADMIN')")
    fun migrateTenant(@PathVariable tenantId: UUID): MigrationResult {
        return tenantMigrationService.migrateTenant(tenantId)
    }
    
    @GetMapping("/{tenantId}/migration-status")
    fun getMigrationStatus(@PathVariable tenantId: UUID): MigrationStatus {
        return tenantMigrationService.getStatus(tenantId)
    }
}
```

### Tenant Data Export/Import

```kotlin
@Service
class TenantDataMigrationService(
    private val jdbcTemplate: JdbcTemplate
) {
    
    fun exportTenantData(tenantId: UUID): File {
        val schemaName = "tenant_${tenantId.toString().replace("-", "_")}"
        val exportFile = File.createTempFile("tenant_${tenantId}_", ".sql")
        
        // Use pg_dump to export tenant schema
        val process = ProcessBuilder(
            "pg_dump",
            "--schema=$schemaName",
            "--file=${exportFile.absolutePath}",
            "--format=custom",
            "myapp"
        ).start()
        
        process.waitFor()
        
        if (process.exitValue() != 0) {
            throw MigrationException("Failed to export tenant data")
        }
        
        return exportFile
    }
    
    fun importTenantData(tenantId: UUID, dataFile: File) {
        val schemaName = "tenant_${tenantId.toString().replace("-", "_")}"
        
        // Create schema if it doesn't exist
        jdbcTemplate.execute("CREATE SCHEMA IF NOT EXISTS $schemaName")
        
        // Use pg_restore to import data
        val process = ProcessBuilder(
            "pg_restore",
            "--schema=$schemaName",
            "--dbname=myapp",
            dataFile.absolutePath
        ).start()
        
        process.waitFor()
        
        if (process.exitValue() != 0) {
            throw MigrationException("Failed to import tenant data")
        }
    }
}
```

## Migration Testing

### Test Migrations in Testcontainers

```kotlin
@SpringBootTest
@Testcontainers
class MigrationTest {
    
    @Container
    val postgres = PostgreSQLContainer<Nothing>("postgres:16").apply {
        withDatabaseName("test")
        withUsername("test")
        withPassword("test")
    }
    
    @Autowired
    private lateinit var dataSource: DataSource
    
    @Test
    fun `should migrate schema successfully`() {
        // Run migrations
        val flyway = Flyway.configure()
            .dataSource(dataSource)
            .locations("classpath:db/migration")
            .load()
        
        val result = flyway.migrate()
        
        // Verify migrations applied
        assertThat(result.migrationsExecuted).isGreaterThan(0)
        assertThat(result.success).isTrue()
    }
    
    @Test
    fun `should handle migration rollback`() {
        // Apply migrations
        val flyway = Flyway.configure()
            .dataSource(dataSource)
            .locations("classpath:db/migration")
            .load()
        
        flyway.migrate()
        
        // Test rollback (if supported)
        // Note: Flyway Community doesn't support undo, use Flyway Teams or manual scripts
    }
}
```

## Monitoring Migrations

### Migration Progress Tracking

```kotlin
@Service
class MigrationProgressService(
    private val jdbcTemplate: JdbcTemplate
) {
    
    fun trackMigrationProgress(migrationId: String, tenantId: UUID) {
        jdbcTemplate.update("""
            INSERT INTO migration_progress (migration_id, tenant_id, status, started_at)
            VALUES (?, ?, 'IN_PROGRESS', NOW())
        """, migrationId, tenantId)
    }
    
    fun completeMigration(migrationId: String, tenantId: UUID) {
        jdbcTemplate.update("""
            UPDATE migration_progress
            SET status = 'COMPLETED', completed_at = NOW()
            WHERE migration_id = ? AND tenant_id = ?
        """, migrationId, tenantId)
    }
    
    fun getMigrationProgress(migrationId: String): MigrationProgress {
        return jdbcTemplate.queryForObject("""
            SELECT 
                COUNT(*) as total_tenants,
                COUNT(*) FILTER (WHERE status = 'COMPLETED') as completed,
                COUNT(*) FILTER (WHERE status = 'FAILED') as failed
            FROM migration_progress
            WHERE migration_id = ?
        """, migrationId) { rs, _ ->
            MigrationProgress(
                totalTenants = rs.getInt("total_tenants"),
                completed = rs.getInt("completed"),
                failed = rs.getInt("failed")
            )
        }!!
    }
}
```

## Best Practices

1. **Always Use Expand-Contract**: Never make breaking changes directly
2. **Test Migrations**: Use Testcontainers to test migrations before production
3. **Backup Before Migration**: Always create backups before major migrations
4. **Monitor Progress**: Track migration progress for all tenants
5. **Handle Failures Gracefully**: Continue migrating other tenants if one fails
6. **Use Transactions**: Wrap migrations in transactions when possible
7. **Batch Large Updates**: Process large data migrations in batches
8. **Schedule During Low Traffic**: Run migrations during maintenance windows
9. **Version Control Migrations**: Never modify existing migration files
10. **Document Breaking Changes**: Clearly document any breaking changes

## References

- [Flyway Documentation](https://flywaydb.org/documentation/)
- [Xata: Zero-Downtime Schema Migrations](https://xata.io/blog/zero-downtime-schema-migrations-postgresql)
- [Neon: Zero Downtime with pgroll](https://neon.com/guides/pgroll)
- [Expand-Contract Pattern](https://www.postgresql.eu/events/pgconfeu2024/schedule/session/5871-postgres-schema-migrations-using-the-expandcontract-pattern/)
