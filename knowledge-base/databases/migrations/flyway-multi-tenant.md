# Flyway Multi-Tenant Migration Patterns

## Overview

Flyway is a popular open-source database migration tool that simplifies version control and deployment of database schema changes. In multi-tenant environments, Flyway enables consistent schema management across multiple tenant databases or schemas while maintaining data isolation and deployment safety.

## Key Concepts

### Flyway Fundamentals

- **Versioned Migrations**: Numbered migrations (V1__init.sql, V2__add_users.sql) that execute once in order
- **Repeatable Migrations**: Migrations (R__function.sql) that execute whenever their checksum changes
- **Baseline**: Establishes a starting point for existing databases without running all historical migrations
- **Schema History Table**: Flyway tracks applied migrations in a `flyway_schema_history` table per schema

### Multi-Tenant Strategies

Flyway supports multiple multi-tenant patterns:

1. **Schema-per-Tenant**: Each tenant has a separate schema in the same database
2. **Database-per-Tenant**: Each tenant has a completely separate database
3. **Shared Database, Separate Schemas**: Multiple tenants share a database but have isolated schemas

## Schema-per-Tenant Pattern

### Configuration

In Spring Boot, configure Flyway for multiple schemas:

```yaml
spring:
  flyway:
    enabled: true
    locations: classpath:db/migration
    baseline-on-migrate: true
    # For single schema (default)
    schemas: public
```

For dynamic schema management, use programmatic configuration:

```kotlin
// FlywayConfiguration.kt
@Configuration
class FlywayConfiguration {
    
    @Bean
    fun flyway(dataSource: DataSource): Flyway {
        return Flyway.configure()
            .dataSource(dataSource)
            .locations("classpath:db/migration")
            .baselineOnMigrate(true)
            .load()
    }
}
```

### Tenant Context Management

Implement tenant context to route migrations to the correct schema:

```kotlin
// TenantContext.kt
object TenantContext {
    private val tenantId = ThreadLocal<String>()
    
    fun setTenantId(id: String) {
        tenantId.set(id)
    }
    
    fun getTenantId(): String? = tenantId.get()
    
    fun clear() {
        tenantId.remove()
    }
}

// TenantInterceptor.kt
@Component
class TenantInterceptor : HandlerInterceptor {
    override fun preHandle(
        request: HttpServletRequest,
        response: HttpServletResponse,
        handler: Any
    ): Boolean {
        val tenantId = request.getHeader("X-Tenant-ID")
        if (tenantId != null) {
            TenantContext.setTenantId(tenantId)
        }
        return true
    }
    
    override fun afterCompletion(
        request: HttpServletRequest,
        response: HttpServletResponse,
        handler: Any,
        ex: Exception?
    ) {
        TenantContext.clear()
    }
}
```

### Dynamic Schema Routing

Create a custom Flyway bean that routes to tenant-specific schemas:

```kotlin
// MultiTenantFlywayConfiguration.kt
@Configuration
class MultiTenantFlywayConfiguration(
    private val tenantService: TenantService
) {
    
    @Bean
    fun flywayMigrator(dataSource: DataSource): FlywayMigrator {
        return FlywayMigrator(dataSource, tenantService)
    }
}

// FlywayMigrator.kt
class FlywayMigrator(
    private val dataSource: DataSource,
    private val tenantService: TenantService
) {
    
    fun migrateAllTenants() {
        val tenants = tenantService.getAllTenants()
        
        for (tenant in tenants) {
            migrateTenant(tenant.id)
        }
    }
    
    fun migrateTenant(tenantId: String) {
        val flyway = Flyway.configure()
            .dataSource(dataSource)
            .schemas(getSchemaName(tenantId))
            .locations("classpath:db/migration")
            .baselineOnMigrate(true)
            .load()
        
        flyway.migrate()
    }
    
    private fun getSchemaName(tenantId: String): String {
        return "tenant_${tenantId.replace("-", "_")}"
    }
}
```

### Tenant Provisioning

When a new tenant is created, automatically provision their schema:

```kotlin
// TenantService.kt
@Service
class TenantService(
    private val tenantRepository: TenantRepository,
    private val flywayMigrator: FlywayMigrator,
    private val jdbcTemplate: JdbcTemplate
) {
    
    @Transactional
    fun createTenant(tenantRequest: CreateTenantRequest): Tenant {
        // Create tenant record
        val tenant = Tenant(
            id = UUID.randomUUID().toString(),
            name = tenantRequest.name,
            createdAt = Instant.now()
        )
        tenantRepository.save(tenant)
        
        // Create schema
        val schemaName = "tenant_${tenant.id.replace("-", "_")}"
        jdbcTemplate.execute("CREATE SCHEMA IF NOT EXISTS $schemaName")
        
        // Run migrations for new tenant
        flywayMigrator.migrateTenant(tenant.id)
        
        return tenant
    }
}
```

## Database-per-Tenant Pattern

### Configuration

For database-per-tenant, configure separate datasources:

```yaml
tenants:
  datasources:
    tenant-1:
      url: jdbc:postgresql://localhost:5432/tenant_1
      username: tenant_1_user
      password: ${TENANT_1_PASSWORD}
      driver-class-name: org.postgresql.Driver
    tenant-2:
      url: jdbc:postgresql://localhost:5432/tenant_2
      username: tenant_2_user
      password: ${TENANT_2_PASSWORD}
      driver-class-name: org.postgresql.Driver
```

### Dynamic DataSource Routing

```kotlin
// TenantDataSourceRouter.kt
@Component
class TenantDataSourceRouter(
    private val tenantService: TenantService
) : AbstractRoutingDataSource() {
    
    override fun determineCurrentLookupKey(): Any? {
        return TenantContext.getTenantId()
    }
    
    @PostConstruct
    fun initializeDataSources() {
        val targetDataSources = mutableMapOf<Any, Any>()
        
        for (tenant in tenantService.getAllTenants()) {
            val dataSource = createDataSource(tenant)
            targetDataSources[tenant.id] = dataSource
        }
        
        setTargetDataSources(targetDataSources)
        afterPropertiesSet()
    }
    
    private fun createDataSource(tenant: Tenant): DataSource {
        return DataSourceBuilder.create()
            .url(tenant.databaseUrl)
            .username(tenant.databaseUsername)
            .password(tenant.databasePassword)
            .driverClassName("org.postgresql.Driver")
            .build()
    }
}

// FlywayInitializer.kt
@Component
class FlywayInitializer(
    private val tenantService: TenantService,
    private val dataSourceRouter: TenantDataSourceRouter
) : ApplicationRunner {
    
    override fun run(args: ApplicationArguments?) {
        for (tenant in tenantService.getAllTenants()) {
            val dataSource = dataSourceRouter.targetDataSources[tenant.id] as DataSource
            
            val flyway = Flyway.configure()
                .dataSource(dataSource)
                .locations("classpath:db/migration")
                .baselineOnMigrate(true)
                .load()
            
            flyway.migrate()
        }
    }
}
```

## Migration File Organization

### Directory Structure

```
src/main/resources/db/migration/
├── V1__initial_schema.sql
├── V2__add_users_table.sql
├── V3__add_audit_columns.sql
├── V4__create_indexes.sql
└── R__create_functions.sql
```

### Naming Conventions

- **Versioned**: `V{version}__{description}.sql` (e.g., `V1__init.sql`)
- **Repeatable**: `R__{description}.sql` (e.g., `R__create_functions.sql`)
- **Undo** (Enterprise): `U{version}__{description}.sql`

### Best Practices

1. **One Change Per Migration**: Each migration should represent a single logical change
2. **Idempotent Repeatable Migrations**: Use `CREATE OR REPLACE` for functions/views
3. **Descriptive Names**: Use clear, descriptive names for easy identification
4. **Small Migrations**: Keep migrations small and focused for easier debugging
5. **Test Migrations**: Always test migrations in a staging environment first

## Migration Examples

### Initial Schema

```sql
-- V1__initial_schema.sql
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email VARCHAR(255) NOT NULL UNIQUE,
    name VARCHAR(255) NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE audit_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id),
    action VARCHAR(50) NOT NULL,
    entity_type VARCHAR(100) NOT NULL,
    entity_id UUID NOT NULL,
    changes JSONB,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_audit_logs_user_id ON audit_logs(user_id);
CREATE INDEX idx_audit_logs_created_at ON audit_logs(created_at);
```

### Adding Columns

```sql
-- V2__add_user_status.sql
ALTER TABLE users ADD COLUMN status VARCHAR(20) DEFAULT 'active';
ALTER TABLE users ADD COLUMN last_login_at TIMESTAMP;

CREATE INDEX idx_users_status ON users(status);
```

### Creating Functions

```sql
-- R__create_audit_trigger.sql
CREATE OR REPLACE FUNCTION audit_trigger_func()
RETURNS TRIGGER AS $$
BEGIN
    INSERT INTO audit_logs (user_id, action, entity_type, entity_id, changes)
    VALUES (
        CURRENT_USER_ID(),
        TG_OP,
        TG_TABLE_NAME,
        NEW.id,
        jsonb_build_object(
            'old', row_to_json(OLD),
            'new', row_to_json(NEW)
        )
    );
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS users_audit_trigger ON users;
CREATE TRIGGER users_audit_trigger
AFTER INSERT OR UPDATE ON users
FOR EACH ROW
EXECUTE FUNCTION audit_trigger_func();
```

## Handling Tenant-Specific Migrations

### Conditional Migrations

For migrations that should only apply to specific tenants:

```kotlin
// TenantAwareMigrationRunner.kt
@Component
class TenantAwareMigrationRunner(
    private val dataSource: DataSource,
    private val tenantService: TenantService
) {
    
    fun runTenantSpecificMigration(
        tenantId: String,
        migrationScript: String
    ) {
        val schemaName = "tenant_${tenantId.replace("-", "_")}"
        
        dataSource.connection.use { connection ->
            connection.createStatement().use { statement ->
                statement.execute("SET search_path TO $schemaName")
                statement.execute(migrationScript)
            }
        }
    }
}
```

### Feature Flag Migrations

Use feature flags to control migration execution:

```sql
-- V3__add_new_feature_column.sql
-- Only applies if feature flag is enabled
DO $$
BEGIN
    IF (SELECT value FROM feature_flags WHERE name = 'new_feature') THEN
        ALTER TABLE users ADD COLUMN new_feature_data JSONB;
    END IF;
END $$;
```

## Monitoring and Validation

### Verify Migration Status

```kotlin
// MigrationStatusService.kt
@Service
class MigrationStatusService(
    private val dataSource: DataSource
) {
    
    fun getMigrationStatus(tenantId: String): List<MigrationInfo> {
        val flyway = Flyway.configure()
            .dataSource(dataSource)
            .schemas("tenant_${tenantId.replace("-", "_")}")
            .load()
        
        return flyway.info().all.map { info ->
            MigrationInfo(
                version = info.version.toString(),
                description = info.description,
                type = info.type.name,
                installedOn = info.installedOn,
                executionTime = info.executionTime,
                success = info.success
            )
        }
    }
}

data class MigrationInfo(
    val version: String,
    val description: String,
    val type: String,
    val installedOn: LocalDateTime?,
    val executionTime: Int,
    val success: Boolean
)
```

### Health Check Endpoint

```kotlin
// MigrationHealthIndicator.kt
@Component
class MigrationHealthIndicator(
    private val migrationStatusService: MigrationStatusService,
    private val tenantService: TenantService
) : HealthIndicator {
    
    override fun health(): Health {
        try {
            for (tenant in tenantService.getAllTenants()) {
                val status = migrationStatusService.getMigrationStatus(tenant.id)
                
                if (status.any { !it.success }) {
                    return Health.down()
                        .withDetail("tenant", tenant.id)
                        .withDetail("failed_migrations", status.filter { !it.success })
                        .build()
                }
            }
            
            return Health.up().build()
        } catch (e: Exception) {
            return Health.down().withException(e).build()
        }
    }
}
```

## Troubleshooting

### Common Issues

**Issue**: Migration fails on one tenant but not others

- **Solution**: Check tenant-specific data or schema differences. Use conditional migrations for tenant-specific logic.

**Issue**: Schema history table conflicts

- **Solution**: Ensure each tenant schema has its own `flyway_schema_history` table. Use `flyway.table` property to customize table name per tenant.

**Issue**: Slow migrations on large tables

- **Solution**: Use `CONCURRENTLY` for index creation, batch data updates, and consider zero-downtime migration patterns.

### Debugging

Enable Flyway debug logging:

```yaml
logging:
  level:
    org.flywaydb: DEBUG
```

## Best Practices Summary

1. **Test Migrations**: Always test in staging before production
2. **Keep Migrations Small**: Easier to debug and rollback if needed
3. **Use Descriptive Names**: Clear naming helps team understanding
4. **Version Control**: Store all migrations in version control
5. **Automate Provisioning**: Automatically run migrations for new tenants
6. **Monitor Status**: Track migration status and failures
7. **Document Changes**: Include comments explaining why changes were made
8. **Plan Rollbacks**: Always have a rollback strategy before deploying
9. **Coordinate Timing**: For schema-per-tenant, coordinate migration timing across tenants
10. **Backup Before Migration**: Always backup databases before running migrations

## References

- [Flyway Official Documentation](https://flywaydb.org/documentation/)
- [Spring Boot Flyway Integration](https://docs.spring.io/spring-boot/docs/current/reference/html/howto.html#howto.data-initialization.migration-tool.flyway)
- [Multi-Tenant Database Patterns](https://www.bytebase.com/blog/multi-tenant-database-architecture-patterns-explained/)
