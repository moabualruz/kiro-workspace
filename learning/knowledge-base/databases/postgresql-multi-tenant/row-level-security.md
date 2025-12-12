# Row-Level Security (RLS) Pattern

## Overview

Row-Level Security (RLS) is a PostgreSQL feature that allows you to restrict which rows users can access in a table based on security policies. In multi-tenant applications, RLS provides tenant isolation by filtering rows based on a tenant_id column, ensuring users can only see their own tenant's data.

## Key Concepts

### What is RLS?

RLS policies are rules attached to tables that automatically filter rows based on the current user or session variables. When enabled, all queries against the table are automatically filtered by the policy.

```sql
-- Enable RLS on a table
ALTER TABLE users ENABLE ROW LEVEL SECURITY;

-- Create a policy
CREATE POLICY tenant_isolation ON users
    USING (tenant_id = current_setting('app.current_tenant')::uuid);
```

### Benefits

- **Scalability**: Handles thousands of tenants in a single schema
- **Simpler Schema Management**: One schema for all tenants
- **Cross-Tenant Queries**: Easy to aggregate data across tenants
- **Automatic Enforcement**: Database enforces isolation, not application code
- **Reduced Migration Complexity**: Schema changes apply once
- **Lower Operational Overhead**: No schema proliferation

### Trade-offs

- **Query Performance**: Every query includes tenant_id filter
- **Index Requirements**: Must index tenant_id on all tables
- **Weaker Isolation**: Logical separation, not physical
- **Backup Complexity**: Cannot backup individual tenants easily
- **Policy Complexity**: Complex policies can be hard to debug
- **Application Coupling**: Requires setting session variables

## Architecture

### Tenant Isolation Flow

```
Request → Extract Tenant ID → Set Session Variable → RLS Policy Filters Rows
```

### Session Variables

PostgreSQL session variables store the current tenant context:

```sql
-- Set tenant context for the session
SET app.current_tenant = 'acme-corp-uuid';

-- Queries are automatically filtered
SELECT * FROM users; -- Only returns rows where tenant_id = 'acme-corp-uuid'
```

## Implementation in Spring Boot with Kotlin

### 1. Database Schema with Tenant Column

```sql
-- Create extension for UUID support
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Users table with tenant_id
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL,
    email VARCHAR(255) NOT NULL,
    name VARCHAR(255) NOT NULL,
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW()
);

-- Critical: Index on tenant_id for performance
CREATE INDEX idx_users_tenant_id ON users(tenant_id);

-- Enable RLS
ALTER TABLE users ENABLE ROW LEVEL SECURITY;

-- Create policy for tenant isolation
CREATE POLICY tenant_isolation_policy ON users
    USING (tenant_id = current_setting('app.current_tenant')::uuid);

-- Policy for INSERT operations
CREATE POLICY tenant_insert_policy ON users
    FOR INSERT
    WITH CHECK (tenant_id = current_setting('app.current_tenant')::uuid);
```

### 2. Tenant Context Management

```kotlin
// TenantContext.kt
object TenantContext {
    private val currentTenant = ThreadLocal<UUID>()
    
    fun setTenantId(tenantId: UUID) {
        currentTenant.set(tenantId)
    }
    
    fun getTenantId(): UUID {
        return currentTenant.get() 
            ?: throw IllegalStateException("No tenant context set")
    }
    
    fun clear() {
        currentTenant.remove()
    }
}
```

### 3. Tenant Interceptor

```kotlin
// TenantInterceptor.kt
@Component
class TenantInterceptor(
    private val tenantRepository: TenantRepository
) : HandlerInterceptor {
    
    override fun preHandle(
        request: HttpServletRequest,
        response: HttpServletResponse,
        handler: Any
    ): Boolean {
        // Extract tenant ID from header or JWT
        val tenantIdString = request.getHeader("X-Tenant-ID")
            ?: extractTenantFromJwt(request)
            ?: throw UnauthorizedException("No tenant specified")
        
        val tenantId = try {
            UUID.fromString(tenantIdString)
        } catch (e: IllegalArgumentException) {
            throw BadRequestException("Invalid tenant ID format")
        }
        
        // Validate tenant exists and is active
        val tenant = tenantRepository.findById(tenantId)
            .orElseThrow { UnauthorizedException("Invalid tenant") }
        
        if (!tenant.isActive) {
            throw UnauthorizedException("Tenant is not active")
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
        val token = request.getHeader("Authorization")?.removePrefix("Bearer ")
        return token?.let { jwtService.extractTenantId(it) }
    }
}
```

### 4. RLS Connection Aspect

Set the session variable before each database transaction:

```kotlin
// RlsAspect.kt
@Aspect
@Component
class RlsAspect(
    private val entityManager: EntityManager
) {
    
    @Before("@annotation(org.springframework.transaction.annotation.Transactional)")
    fun setTenantContext() {
        val tenantId = TenantContext.getTenantId()
        
        // Set PostgreSQL session variable
        entityManager.createNativeQuery(
            "SET app.current_tenant = :tenantId"
        ).setParameter("tenantId", tenantId.toString())
         .executeUpdate()
    }
}
```

### 5. Alternative: JDBC Interceptor

For more control, use a JDBC connection interceptor:

```kotlin
// TenantConnectionInterceptor.kt
@Component
class TenantConnectionInterceptor : ConnectionProvider {
    
    @Autowired
    private lateinit var dataSource: DataSource
    
    override fun getConnection(): Connection {
        val connection = dataSource.connection
        setTenantContext(connection)
        return connection
    }
    
    private fun setTenantContext(connection: Connection) {
        val tenantId = TenantContext.getTenantId()
        
        connection.createStatement().use { statement ->
            statement.execute("SET app.current_tenant = '$tenantId'")
        }
    }
    
    override fun closeConnection(connection: Connection) {
        connection.close()
    }
}
```

### 6. Entity with Tenant ID

```kotlin
// User.kt
@Entity
@Table(name = "users")
data class User(
    @Id
    @GeneratedValue(strategy = GenerationType.AUTO)
    val id: UUID? = null,
    
    @Column(name = "tenant_id", nullable = false)
    val tenantId: UUID,
    
    @Column(nullable = false)
    val email: String,
    
    @Column(nullable = false)
    val name: String,
    
    @Column(name = "created_at")
    val createdAt: Instant = Instant.now(),
    
    @Column(name = "updated_at")
    val updatedAt: Instant = Instant.now()
)
```

### 7. Repository with Automatic Tenant Injection

```kotlin
// UserRepository.kt
interface UserRepository : JpaRepository<User, UUID> {
    // RLS automatically filters by tenant_id
    fun findByEmail(email: String): User?
    
    // All queries are automatically tenant-scoped
    fun findAll(): List<User>
}

// Service layer
@Service
class UserService(
    private val userRepository: UserRepository
) {
    
    fun createUser(email: String, name: String): User {
        // Automatically inject tenant_id
        val tenantId = TenantContext.getTenantId()
        
        val user = User(
            tenantId = tenantId,
            email = email,
            name = name
        )
        
        return userRepository.save(user)
    }
    
    fun findByEmail(email: String): User? {
        // RLS automatically filters by current tenant
        return userRepository.findByEmail(email)
    }
}
```

## Advanced RLS Policies

### Policy for Different Roles

```sql
-- Policy for regular users (see only their tenant)
CREATE POLICY tenant_user_policy ON users
    FOR SELECT
    USING (tenant_id = current_setting('app.current_tenant')::uuid);

-- Policy for admin users (see all tenants)
CREATE POLICY admin_policy ON users
    FOR ALL
    USING (
        current_setting('app.user_role', true) = 'admin'
        OR tenant_id = current_setting('app.current_tenant')::uuid
    );
```

### Policy with Multiple Conditions

```sql
-- Users can only see active records in their tenant
CREATE POLICY tenant_active_policy ON users
    USING (
        tenant_id = current_setting('app.current_tenant')::uuid
        AND status = 'active'
    );
```

### Bypass RLS for System Operations

```sql
-- Create a system user that bypasses RLS
CREATE USER system_admin WITH BYPASSRLS;

-- Or temporarily disable RLS for a session
SET SESSION AUTHORIZATION system_admin;
-- Perform system operations
RESET SESSION AUTHORIZATION;
```

## Performance Optimization

### 1. Index Strategy

**Critical**: Index tenant_id on every table:

```sql
-- Composite indexes with tenant_id first
CREATE INDEX idx_users_tenant_email ON users(tenant_id, email);
CREATE INDEX idx_orders_tenant_created ON orders(tenant_id, created_at DESC);
CREATE INDEX idx_products_tenant_category ON products(tenant_id, category_id);
```

### 2. Partition by Tenant

For very large tables, consider partitioning by tenant_id:

```sql
-- Create partitioned table
CREATE TABLE orders (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    amount DECIMAL(10,2),
    created_at TIMESTAMP DEFAULT NOW()
) PARTITION BY LIST (tenant_id);

-- Create partitions for specific tenants
CREATE TABLE orders_tenant_acme PARTITION OF orders
    FOR VALUES IN ('acme-uuid');

CREATE TABLE orders_tenant_globex PARTITION OF orders
    FOR VALUES IN ('globex-uuid');

-- Default partition for other tenants
CREATE TABLE orders_default PARTITION OF orders DEFAULT;
```

### 3. Query Performance Monitoring

```kotlin
// Monitor slow queries with tenant context
@Aspect
@Component
class QueryPerformanceAspect {
    
    private val logger = LoggerFactory.getLogger(javaClass)
    
    @Around("execution(* com.example.repository.*.*(..))")
    fun logQueryPerformance(joinPoint: ProceedingJoinPoint): Any? {
        val tenantId = TenantContext.getTenantId()
        val start = System.currentTimeMillis()
        
        return try {
            joinPoint.proceed()
        } finally {
            val duration = System.currentTimeMillis() - start
            if (duration > 1000) {
                logger.warn(
                    "Slow query detected: tenant={}, method={}, duration={}ms",
                    tenantId,
                    joinPoint.signature.name,
                    duration
                )
            }
        }
    }
}
```

### 4. Connection Pooling

RLS works well with connection pooling since session variables are set per transaction:

```yaml
spring:
  datasource:
    hikari:
      maximum-pool-size: 50  # Can handle more tenants
      minimum-idle: 10
      connection-timeout: 30000
```

## Security Best Practices

### 1. Always Set Session Variable

```kotlin
// NEVER execute queries without setting tenant context
fun dangerousQuery() {
    // ❌ BAD: No tenant context set
    userRepository.findAll() // Could return all tenants' data if RLS fails
}

fun safeQuery() {
    // ✅ GOOD: Tenant context set by interceptor
    // RLS policy enforces isolation
    userRepository.findAll() // Only returns current tenant's data
}
```

### 2. Validate Tenant ID

```kotlin
fun validateTenantId(tenantId: UUID): Boolean {
    // Verify tenant exists and is active
    return tenantRepository.existsByIdAndIsActive(tenantId, true)
}
```

### 3. Audit Logging

```kotlin
@Aspect
@Component
class TenantAuditAspect {
    
    @AfterReturning("@annotation(org.springframework.web.bind.annotation.PostMapping)")
    fun logDataModification(joinPoint: JoinPoint) {
        val tenantId = TenantContext.getTenantId()
        val method = joinPoint.signature.name
        
        auditLogger.info(
            "Data modification: tenant={}, method={}, user={}",
            tenantId,
            method,
            SecurityContextHolder.getContext().authentication.name
        )
    }
}
```

### 4. Test RLS Policies

```kotlin
@SpringBootTest
class RlsPolicyTest {
    
    @Autowired
    private lateinit var userRepository: UserRepository
    
    @Autowired
    private lateinit var entityManager: EntityManager
    
    @Test
    fun `should only return current tenant users`() {
        // Setup: Create users for two tenants
        val tenant1 = UUID.randomUUID()
        val tenant2 = UUID.randomUUID()
        
        createUser(tenant1, "user1@tenant1.com")
        createUser(tenant2, "user2@tenant2.com")
        
        // Set tenant context to tenant1
        setTenantContext(tenant1)
        
        // Query should only return tenant1 users
        val users = userRepository.findAll()
        
        assertThat(users).hasSize(1)
        assertThat(users[0].email).isEqualTo("user1@tenant1.com")
    }
    
    private fun setTenantContext(tenantId: UUID) {
        entityManager.createNativeQuery("SET app.current_tenant = :tenantId")
            .setParameter("tenantId", tenantId.toString())
            .executeUpdate()
    }
}
```

## Comparison with Schema-Per-Tenant

| Aspect | RLS | Schema-Per-Tenant |
|--------|-----|-------------------|
| Tenant Limit | 10,000+ | < 1,000 |
| Query Performance | Requires tenant_id index | No filtering needed |
| Schema Management | Single schema | Multiple schemas |
| Backup/Restore | Whole database | Per-tenant |
| Cross-Tenant Queries | Easy | Difficult |
| Isolation Strength | Logical | Physical |
| Operational Complexity | Low | High |
| Migration Complexity | Low | High |

## When to Use RLS

**Use RLS when:**

- You have > 1,000 tenants
- Tenants have small to medium datasets
- Cross-tenant analytics are required
- Simpler operational management is preferred
- You want database-enforced isolation
- Schema changes need to be simple

**Consider Schema-Per-Tenant instead when:**

- You have < 1,000 tenants
- Strong physical isolation is required
- Per-tenant backup/restore is critical
- Tenants have very large datasets
- You may migrate tenants to separate databases

## Common Pitfalls

### 1. Forgetting to Set Session Variable

```kotlin
// ❌ BAD: RLS policy will fail if session variable not set
fun getUsersWithoutContext() {
    return userRepository.findAll() // Throws error or returns no data
}

// ✅ GOOD: Always set via interceptor or aspect
@Transactional
fun getUsersWithContext() {
    // Interceptor sets TenantContext
    // Aspect sets session variable
    return userRepository.findAll()
}
```

### 2. Missing Indexes

```sql
-- ❌ BAD: No index on tenant_id
CREATE TABLE orders (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    amount DECIMAL(10,2)
);

-- ✅ GOOD: Index on tenant_id
CREATE TABLE orders (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    amount DECIMAL(10,2)
);
CREATE INDEX idx_orders_tenant_id ON orders(tenant_id);
```

### 3. Not Testing RLS Policies

Always test that RLS policies work correctly:

```kotlin
@Test
fun `should prevent cross-tenant data access`() {
    val tenant1 = UUID.randomUUID()
    val tenant2 = UUID.randomUUID()
    
    // Create user in tenant1
    setTenantContext(tenant1)
    val user1 = createUser("user@tenant1.com")
    
    // Switch to tenant2
    setTenantContext(tenant2)
    
    // Should not find tenant1's user
    val found = userRepository.findById(user1.id)
    assertThat(found).isEmpty()
}
```

## References

- [PostgreSQL RLS Documentation](https://www.postgresql.org/docs/16/ddl-rowsecurity.html)
- [Nile.dev: Shipping Multi-tenant SaaS using RLS](https://www.thenile.dev/blog/multi-tenant-rls)
- [AWS: Multi-tenant Data Isolation with RLS](https://aws.amazon.com/blogs/database/multi-tenant-data-isolation-with-postgresql-row-level-security/)
- [Rico Fritzsche: Mastering PostgreSQL RLS](https://ricofritzsche.me/mastering-postgresql-row-level-security-rls-for-rock-solid-multi-tenancy/)
