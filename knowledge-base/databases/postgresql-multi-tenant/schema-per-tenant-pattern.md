# Schema-Per-Tenant Pattern

## Overview

The schema-per-tenant pattern is a multi-tenancy isolation strategy where each tenant gets their own PostgreSQL schema within a shared database. This provides strong data isolation while maintaining operational simplicity compared to database-per-tenant approaches.

## Key Concepts

### What is a Schema?

In PostgreSQL, a schema is a namespace that contains database objects (tables, views, functions, etc.). Multiple schemas can exist within a single database, providing logical separation of data.

```sql
-- Create a schema for a tenant
CREATE SCHEMA tenant_acme;

-- Create tables within the tenant schema
CREATE TABLE tenant_acme.users (
    id SERIAL PRIMARY KEY,
    email VARCHAR(255) NOT NULL,
    created_at TIMESTAMP DEFAULT NOW()
);
```

### Benefits

- **Strong Isolation**: Each tenant's data is physically separated at the schema level
- **Easier Backup/Restore**: Can backup/restore individual tenant schemas
- **Simpler Queries**: No need for tenant_id filters in every query
- **Performance**: Better query planner optimization without tenant_id conditions
- **Security**: PostgreSQL permissions can be set per schema
- **Migration Flexibility**: Can migrate individual tenants to separate databases later

### Trade-offs

- **Connection Overhead**: Requires setting search_path per connection
- **Schema Proliferation**: Managing thousands of schemas can be complex
- **Cross-Tenant Queries**: More difficult to aggregate data across tenants
- **Migration Complexity**: Schema changes must be applied to all tenant schemas
- **Connection Pooling**: Requires careful PgBouncer configuration

## Architecture

### Tenant Routing

The application must route each request to the correct tenant schema:

```
Request → Extract Tenant ID → Set search_path → Execute Query
```

### Dynamic Schema Switching

PostgreSQL uses the `search_path` setting to determine which schema to use for unqualified table names:

```sql
-- Set the search path for the current session
SET search_path TO tenant_acme, public;

-- Now queries use tenant_acme schema by default
SELECT * FROM users; -- Queries tenant_acme.users
```

## Implementation in Spring Boot with Kotlin

### 1. Tenant Context Management

```kotlin
// TenantContext.kt
object TenantContext {
    private val currentTenant = ThreadLocal<String>()
    
    fun setTenantId(tenantId: String) {
        currentTenant.set(tenantId)
    }
    
    fun getTenantId(): String {
        return currentTenant.get() 
            ?: throw IllegalStateException("No tenant context set")
    }
    
    fun clear() {
        currentTenant.remove()
    }
}
```

### 2. Tenant Interceptor

Extract tenant ID from HTTP headers or JWT claims:

```kotlin
// TenantInterceptor.kt
@Component
class TenantInterceptor : HandlerInterceptor {
    
    override fun preHandle(
        request: HttpServletRequest,
        response: HttpServletResponse,
        handler: Any
    ): Boolean {
        // Extract tenant ID from header
        val tenantId = request.getHeader("X-Tenant-ID")
            ?: extractTenantFromJwt(request)
            ?: throw UnauthorizedException("No tenant specified")
        
        // Validate tenant exists
        if (!isValidTenant(tenantId)) {
            throw UnauthorizedException("Invalid tenant: $tenantId")
        }
        
        TenantContext.setTenantId(tenantId)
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
    
    private fun extractTenantFromJwt(request: HttpServletRequest): String? {
        // Extract from JWT claims
        val token = request.getHeader("Authorization")?.removePrefix("Bearer ")
        return token?.let { jwtService.extractTenantId(it) }
    }
    
    private fun isValidTenant(tenantId: String): Boolean {
        // Validate against tenant registry
        return tenantRepository.existsByTenantId(tenantId)
    }
}
```

### 3. Tenant-Aware DataSource

Configure Hibernate to set search_path before each transaction:

```kotlin
// TenantConnectionProvider.kt
@Component
class TenantConnectionProvider(
    private val dataSource: DataSource
) : MultiTenantConnectionProvider<String> {
    
    override fun getAnyConnection(): Connection {
        return dataSource.connection
    }
    
    override fun releaseAnyConnection(connection: Connection) {
        connection.close()
    }
    
    override fun getConnection(tenantIdentifier: String): Connection {
        val connection = dataSource.connection
        
        // Set search_path to tenant schema
        connection.createStatement().use { statement ->
            val schemaName = "tenant_${tenantIdentifier}"
            statement.execute("SET search_path TO $schemaName, public")
        }
        
        return connection
    }
    
    override fun releaseConnection(tenantIdentifier: String, connection: Connection) {
        // Reset search_path to default
        connection.createStatement().use { statement ->
            statement.execute("SET search_path TO public")
        }
        connection.close()
    }
    
    override fun supportsAggressiveRelease(): Boolean = false
    
    override fun isUnwrappableAs(unwrapType: Class<*>): Boolean = false
    
    override fun <T : Any> unwrap(unwrapType: Class<T>): T {
        throw UnsupportedOperationException("Unwrap not supported")
    }
}
```

### 4. Tenant Identifier Resolver

```kotlin
// CurrentTenantIdentifierResolver.kt
@Component
class CurrentTenantIdentifierResolver : CurrentTenantIdentifierResolver<String> {
    
    override fun resolveCurrentTenantIdentifier(): String {
        return TenantContext.getTenantId()
    }
    
    override fun validateExistingCurrentSessions(): Boolean {
        return true
    }
}
```

### 5. Hibernate Configuration

```kotlin
// HibernateConfig.kt
@Configuration
@EnableJpaRepositories(basePackages = ["com.example.repository"])
class HibernateConfig(
    private val tenantConnectionProvider: TenantConnectionProvider,
    private val tenantIdentifierResolver: CurrentTenantIdentifierResolver
) {
    
    @Bean
    fun entityManagerFactory(
        dataSource: DataSource,
        jpaProperties: JpaProperties
    ): LocalContainerEntityManagerFactoryBean {
        val em = LocalContainerEntityManagerFactoryBean()
        em.dataSource = dataSource
        em.setPackagesToScan("com.example.domain")
        
        val vendorAdapter = HibernateJpaVendorAdapter()
        em.jpaVendorAdapter = vendorAdapter
        
        val properties = HashMap<String, Any>()
        properties["hibernate.multiTenancy"] = "SCHEMA"
        properties["hibernate.multi_tenant_connection_provider"] = tenantConnectionProvider
        properties["hibernate.tenant_identifier_resolver"] = tenantIdentifierResolver
        properties["hibernate.hbm2ddl.auto"] = "validate"
        
        em.setJpaPropertyMap(properties)
        return em
    }
}
```

### 6. Application Configuration

```yaml
# application.yml
spring:
  datasource:
    url: jdbc:postgresql://localhost:5432/myapp
    username: app_user
    password: ${DB_PASSWORD}
    hikari:
      maximum-pool-size: 20
      minimum-idle: 5
      connection-timeout: 30000
      
  jpa:
    properties:
      hibernate:
        dialect: org.hibernate.dialect.PostgreSQLDialect
        format_sql: true
        show_sql: false
```

## Schema Naming Conventions

### Recommended Pattern

```
tenant_{tenant_id}
```

Examples:

- `tenant_acme`
- `tenant_globex`
- `tenant_initech`

### Validation Rules

- Use lowercase alphanumeric characters and underscores only
- Prefix with `tenant_` to avoid conflicts with system schemas
- Limit length to 63 characters (PostgreSQL identifier limit)
- Sanitize tenant IDs to prevent SQL injection

```kotlin
fun sanitizeTenantId(tenantId: String): String {
    require(tenantId.matches(Regex("^[a-z0-9_]+$"))) {
        "Tenant ID must contain only lowercase letters, numbers, and underscores"
    }
    require(tenantId.length <= 50) {
        "Tenant ID must be 50 characters or less"
    }
    return "tenant_$tenantId"
}
```

## Schema Provisioning

### Automated Provisioning

```kotlin
// TenantProvisioningService.kt
@Service
class TenantProvisioningService(
    private val jdbcTemplate: JdbcTemplate,
    private val flywayConfig: FlywayConfiguration
) {
    
    fun provisionTenant(tenantId: String) {
        val schemaName = sanitizeTenantId(tenantId)
        
        // 1. Create schema
        jdbcTemplate.execute("CREATE SCHEMA IF NOT EXISTS $schemaName")
        
        // 2. Run Flyway migrations for the tenant schema
        val flyway = Flyway.configure()
            .dataSource(flywayConfig.dataSource)
            .schemas(schemaName)
            .locations("classpath:db/migration")
            .load()
        
        flyway.migrate()
        
        // 3. Grant permissions
        jdbcTemplate.execute("""
            GRANT USAGE ON SCHEMA $schemaName TO app_user;
            GRANT ALL PRIVILEGES ON ALL TABLES IN SCHEMA $schemaName TO app_user;
            GRANT ALL PRIVILEGES ON ALL SEQUENCES IN SCHEMA $schemaName TO app_user;
        """.trimIndent())
        
        // 4. Set default privileges for future objects
        jdbcTemplate.execute("""
            ALTER DEFAULT PRIVILEGES IN SCHEMA $schemaName
            GRANT ALL ON TABLES TO app_user;
            
            ALTER DEFAULT PRIVILEGES IN SCHEMA $schemaName
            GRANT ALL ON SEQUENCES TO app_user;
        """.trimIndent())
    }
}
```

## Performance Considerations

### Connection Pooling

Each connection must set `search_path`, which adds overhead. Use connection pooling effectively:

```kotlin
// Configure HikariCP for optimal performance
spring:
  datasource:
    hikari:
      maximum-pool-size: 20  # Adjust based on tenant count and load
      minimum-idle: 5
      connection-timeout: 30000
      idle-timeout: 600000
      max-lifetime: 1800000
```

### Query Performance

- **Benefit**: No tenant_id filtering needed in queries
- **Benefit**: Better query planner optimization
- **Consideration**: Ensure indexes exist in all tenant schemas

### Monitoring

Track schema-specific metrics:

```sql
-- Monitor schema sizes
SELECT 
    schemaname,
    pg_size_pretty(sum(pg_total_relation_size(schemaname||'.'||tablename))::bigint) as size
FROM pg_tables
WHERE schemaname LIKE 'tenant_%'
GROUP BY schemaname
ORDER BY sum(pg_total_relation_size(schemaname||'.'||tablename)) DESC;
```

## Security Best Practices

### 1. Schema Isolation

```sql
-- Revoke public access
REVOKE ALL ON SCHEMA tenant_acme FROM PUBLIC;

-- Grant access only to application user
GRANT USAGE ON SCHEMA tenant_acme TO app_user;
```

### 2. Search Path Security

Always explicitly set search_path to prevent schema injection:

```kotlin
// NEVER do this (vulnerable to injection)
val schemaName = request.getParameter("schema")
statement.execute("SET search_path TO $schemaName")

// ALWAYS validate and sanitize
val tenantId = validateTenantId(request.getParameter("tenantId"))
val schemaName = sanitizeTenantId(tenantId)
statement.execute("SET search_path TO $schemaName, public")
```

### 3. Prepared Statements

Use prepared statements for all queries:

```kotlin
// Safe: Uses prepared statement
val users = jdbcTemplate.query(
    "SELECT * FROM users WHERE email = ?",
    arrayOf(email)
) { rs, _ -> mapUser(rs) }
```

## Comparison with RLS

| Aspect | Schema-Per-Tenant | Row-Level Security |
|--------|-------------------|-------------------|
| Isolation | Strong (schema-level) | Moderate (row-level) |
| Query Complexity | Simple (no filters) | Complex (filters required) |
| Performance | Better for large tenants | Better for many small tenants |
| Backup/Restore | Per-tenant | Whole database |
| Cross-Tenant Queries | Difficult | Easy |
| Schema Changes | Apply to all schemas | Single schema |
| Tenant Count | Best for < 1000 tenants | Scales to 10,000+ tenants |

## When to Use Schema-Per-Tenant

**Use schema-per-tenant when:**

- You have < 1000 tenants
- Tenants have large datasets (> 100K rows per tenant)
- Strong data isolation is required (compliance, security)
- Per-tenant backup/restore is needed
- You may migrate tenants to separate databases later
- Cross-tenant queries are rare

**Consider RLS instead when:**

- You have > 1000 tenants
- Tenants have small datasets (< 10K rows per tenant)
- Cross-tenant analytics are common
- Simpler schema management is preferred

## References

- [PostgreSQL Schema Documentation](https://www.postgresql.org/docs/16/ddl-schemas.html)
- [Hibernate Multi-Tenancy Guide](https://docs.jboss.org/hibernate/orm/6.0/userguide/html_single/Hibernate_User_Guide.html#multitenacy)
- [Nile.dev: Multi-tenant RLS vs Schema-per-tenant](https://www.thenile.dev/blog/multi-tenant-rls)
- [AWS: Multi-tenant Data Isolation](https://aws.amazon.com/blogs/database/multi-tenant-data-isolation-with-postgresql-row-level-security/)
