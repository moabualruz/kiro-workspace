# Multi-Tenancy Architecture: Comprehensive Guide

**Last Updated**: November 2025  
**Research Sources**: 2024-2025 industry best practices, Azure SaaS patterns, Bytebase analysis, Medium technical articles

---

## Overview

Multi-tenancy is the backbone of modern SaaS platforms, enabling a single application instance to serve multiple customers (tenants) while keeping their data and configurations completely isolated. This guide covers architectural patterns, implementation strategies, security considerations, and language-specific implementations.

**Key Principle**: Choose your multi-tenancy model based on your specific requirements for data isolation, scalability, performance, and operational complexity.

---

## Table of Contents

1. [Core Concepts](#core-concepts)
2. [Tenancy Models](#tenancy-models)
3. [Tenant Routing Strategies](#tenant-routing-strategies)
4. [Tenant Context Propagation](#tenant-context-propagation)
5. [Tenant Lifecycle Management](#tenant-lifecycle-management)
6. [Security & Isolation](#security--isolation)
7. [Performance Optimization](#performance-optimization)
8. [Language-Specific Implementations](#language-specific-implementations)
9. [Related Resources](#related-resources)

---

## Core Concepts

### Tenant
A customer or organization using your SaaS platform. Each tenant has isolated data, configuration, and often custom branding.

### Tenant ID
A unique identifier for each tenant, typically a UUID or numeric ID used to route requests and filter data.

### Tenant Context
Runtime information about the current tenant, including tenant ID, plan, region, feature flags, and resource limits.

### Data Isolation
The guarantee that one tenant cannot access another tenant's data through any means (application logic, database queries, or API calls).

### Tenant Routing
The mechanism for determining which tenant a request belongs to (headers, JWT claims, subdomains, etc.).

---

## Tenancy Models

### Model 1: Shared Database, Shared Schema (Shared Everything)

**Architecture**: All tenants share the same database and schema. Tenant ID is a column in every table.

**Pros**:
- Simplest to implement
- Lowest operational overhead
- Easiest to scale horizontally
- Minimal resource consumption

**Cons**:
- Highest security risk (accidental data leakage)
- Difficult to customize per tenant
- Complex backup/restore per tenant
- Noisy neighbor problem (one tenant's queries affect others)

**Best For**: Early-stage SaaS, low-security requirements, high tenant count

**Implementation Pattern**:
```sql
CREATE TABLE users (
  id UUID PRIMARY KEY,
  tenant_id UUID NOT NULL,
  name VARCHAR(255) NOT NULL,
  email VARCHAR(255) NOT NULL,
  UNIQUE(tenant_id, email)
);

CREATE INDEX idx_users_tenant_id ON users(tenant_id);
```

**Security Consideration**: Every query MUST include `WHERE tenant_id = ?` filter. Use application-level enforcement or PostgreSQL RLS.

---

### Model 2: Shared Database, Separate Schemas (Schema-Per-Tenant)

**Architecture**: All tenants share the same database but have separate schemas. Each schema contains the same table structure.

**Pros**:
- Good balance of isolation and efficiency
- Easier per-tenant customization
- Simpler per-tenant backup/restore
- Better performance isolation than shared schema
- Easier to migrate tenants between databases

**Cons**:
- More complex connection management
- Higher memory usage (more schema objects)
- Requires schema migration tooling
- Connection pooling complexity

**Best For**: Mid-market SaaS, moderate security requirements, 100-10,000 tenants

**Implementation Pattern**:
```sql
-- Create schema per tenant
CREATE SCHEMA tenant_abc123;

-- Create tables in tenant schema
CREATE TABLE tenant_abc123.users (
  id UUID PRIMARY KEY,
  name VARCHAR(255) NOT NULL,
  email VARCHAR(255) NOT NULL UNIQUE
);

-- Application connects to specific schema
-- Connection string: postgresql://user:pass@host/db?search_path=tenant_abc123
```

**Connection Management**:
```kotlin
// Spring Boot example
fun getTenantDataSource(tenantId: String): DataSource {
    val dataSource = HikariDataSource()
    dataSource.jdbcUrl = "jdbc:postgresql://localhost/saas_db?search_path=tenant_$tenantId"
    dataSource.username = "app_user"
    dataSource.password = "password"
    return dataSource
}
```

---

### Model 3: Database-Per-Tenant (Separate Databases)

**Architecture**: Each tenant has a completely separate database instance.

**Pros**:
- Maximum data isolation
- Complete per-tenant customization
- Easiest per-tenant backup/restore
- Best performance isolation
- Regulatory compliance (data residency)

**Cons**:
- Highest operational complexity
- Highest resource consumption
- Difficult to scale to thousands of tenants
- Complex cross-tenant reporting
- Expensive infrastructure

**Best For**: Enterprise SaaS, high-security requirements, <100 tenants, data residency requirements

**Implementation Pattern**:
```kotlin
// Spring Boot with dynamic datasource routing
@Configuration
class TenantDataSourceConfig {
    private val tenantDataSources = mutableMapOf<String, DataSource>()
    
    fun getDataSource(tenantId: String): DataSource {
        return tenantDataSources.getOrPut(tenantId) {
            createDataSource(tenantId)
        }
    }
    
    private fun createDataSource(tenantId: String): DataSource {
        val dataSource = HikariDataSource()
        dataSource.jdbcUrl = "jdbc:postgresql://localhost/tenant_$tenantId"
        dataSource.username = "app_user"
        dataSource.password = "password"
        return dataSource
    }
}
```

---

### Model 4: Hybrid Approach

**Architecture**: Combine multiple models based on tenant tier or requirements.

**Example**:
- Free tier: Shared database, shared schema
- Professional tier: Shared database, separate schema
- Enterprise tier: Separate database

**Pros**:
- Cost-effective for diverse customer base
- Flexible scaling
- Meets different security requirements

**Cons**:
- Operational complexity
- Migration complexity between tiers
- Inconsistent architecture

---

## Tenant Routing Strategies

### Strategy 1: HTTP Header

**Implementation**: Tenant ID passed in custom HTTP header.

```http
GET /api/users HTTP/1.1
Host: api.example.com
X-Tenant-ID: tenant-abc123
Authorization: Bearer token
```

**Pros**: Simple, explicit, works with all HTTP clients

**Cons**: Requires client cooperation, easy to spoof

**Language Examples**:

**Kotlin/Spring Boot**:
```kotlin
@RestController
@RequestMapping("/api")
class UserController(
    private val tenantContext: TenantContext
) {
    @GetMapping("/users")
    fun getUsers(): List<User> {
        val tenantId = tenantContext.getCurrentTenantId()
        return userService.getUsersByTenant(tenantId)
    }
}

@Component
class TenantContext(
    private val request: HttpServletRequest
) {
    fun getCurrentTenantId(): String {
        return request.getHeader("X-Tenant-ID")
            ?: throw TenantNotProvidedException()
    }
}
```

**TypeScript/Express**:
```typescript
app.use((req, res, next) => {
    const tenantId = req.headers['x-tenant-id'] as string;
    if (!tenantId) {
        return res.status(400).json({ error: 'X-Tenant-ID header required' });
    }
    req.tenantId = tenantId;
    next();
});
```

**Python/FastAPI**:
```python
from fastapi import Header, HTTPException

async def get_users(x_tenant_id: str = Header(...)):
    if not x_tenant_id:
        raise HTTPException(status_code=400, detail="X-Tenant-ID header required")
    return await user_service.get_users_by_tenant(x_tenant_id)
```

---

### Strategy 2: JWT Claims

**Implementation**: Tenant ID embedded in JWT token claims.

```json
{
  "sub": "user-123",
  "tenant_id": "tenant-abc123",
  "email": "user@example.com",
  "iat": 1700000000,
  "exp": 1700086400
}
```

**Pros**: Secure, no additional headers needed, works with stateless auth

**Cons**: Requires JWT implementation, tenant ID fixed at token issue time

**Language Examples**:

**Kotlin/Spring Boot**:
```kotlin
@Component
class JwtTenantContext(
    private val jwtTokenProvider: JwtTokenProvider
) {
    fun getCurrentTenantId(): String {
        val authentication = SecurityContextHolder.getContext().authentication
        val jwt = authentication.credentials as String
        return jwtTokenProvider.getTenantIdFromToken(jwt)
    }
}

@Component
class JwtTokenProvider {
    fun getTenantIdFromToken(token: String): String {
        val claims = Jwts.parserBuilder()
            .setSigningKey(getSigningKey())
            .build()
            .parseClaimsJws(token)
            .body
        return claims["tenant_id"] as String
    }
}
```

**TypeScript/Express with jsonwebtoken**:
```typescript
import jwt from 'jsonwebtoken';

function extractTenantFromJWT(token: string): string {
    const decoded = jwt.verify(token, process.env.JWT_SECRET) as any;
    return decoded.tenant_id;
}

app.use((req, res, next) => {
    const authHeader = req.headers.authorization;
    if (!authHeader) {
        return res.status(401).json({ error: 'Authorization header required' });
    }
    
    const token = authHeader.split(' ')[1];
    try {
        req.tenantId = extractTenantFromJWT(token);
        next();
    } catch (error) {
        res.status(401).json({ error: 'Invalid token' });
    }
});
```

---

### Strategy 3: Subdomain

**Implementation**: Tenant ID derived from subdomain.

```
https://tenant-abc123.example.com/api/users
https://acme-corp.example.com/api/users
```

**Pros**: User-friendly, supports custom domains, works with cookies

**Cons**: Requires DNS configuration, not suitable for all use cases

**Language Examples**:

**Kotlin/Spring Boot**:
```kotlin
@Component
class SubdomainTenantContext(
    private val request: HttpServletRequest
) {
    fun getCurrentTenantId(): String {
        val host = request.serverName
        val parts = host.split(".")
        
        return when {
            parts.size >= 3 -> parts[0] // tenant-abc123.example.com
            else -> throw TenantNotProvidedException()
        }
    }
}
```

**TypeScript/Express**:
```typescript
app.use((req, res, next) => {
    const host = req.hostname;
    const parts = host.split('.');
    
    if (parts.length >= 3) {
        req.tenantId = parts[0];
        next();
    } else {
        res.status(400).json({ error: 'Invalid subdomain' });
    }
});
```

---

### Strategy 4: URL Path

**Implementation**: Tenant ID in URL path.

```
https://api.example.com/tenants/tenant-abc123/users
https://api.example.com/v1/tenant-abc123/users
```

**Pros**: Explicit, works with all clients, supports multiple tenants in same session

**Cons**: Verbose URLs, requires careful routing

**Language Examples**:

**Kotlin/Spring Boot**:
```kotlin
@RestController
@RequestMapping("/api/tenants/{tenantId}")
class UserController(
    private val userService: UserService
) {
    @GetMapping("/users")
    fun getUsers(@PathVariable tenantId: String): List<User> {
        return userService.getUsersByTenant(tenantId)
    }
}
```

**TypeScript/Express**:
```typescript
app.get('/api/tenants/:tenantId/users', (req, res) => {
    const tenantId = req.params.tenantId;
    const users = userService.getUsersByTenant(tenantId);
    res.json(users);
});
```

---

## Tenant Context Propagation

### Propagation Across Layers

Tenant context must be available throughout the request lifecycle:

```
HTTP Request
    ↓
Controller (extract tenant ID)
    ↓
Service Layer (use tenant context)
    ↓
Repository Layer (filter by tenant)
    ↓
Database
```

### Implementation Patterns

**Kotlin/Spring Boot with ThreadLocal**:
```kotlin
@Component
class TenantContextHolder {
    companion object {
        private val tenantIdThreadLocal = ThreadLocal<String>()
        
        fun setTenantId(tenantId: String) {
            tenantIdThreadLocal.set(tenantId)
        }
        
        fun getTenantId(): String {
            return tenantIdThreadLocal.get() 
                ?: throw TenantNotProvidedException()
        }
        
        fun clear() {
            tenantIdThreadLocal.remove()
        }
    }
}

@Component
class TenantContextInterceptor : HandlerInterceptor {
    override fun preHandle(
        request: HttpServletRequest,
        response: HttpServletResponse,
        handler: Any
    ): Boolean {
        val tenantId = request.getHeader("X-Tenant-ID")
        TenantContextHolder.setTenantId(tenantId)
        return true
    }
    
    override fun afterCompletion(
        request: HttpServletRequest,
        response: HttpServletResponse,
        handler: Any,
        ex: Exception?
    ) {
        TenantContextHolder.clear()
    }
}
```

**TypeScript/Express with AsyncLocalStorage**:
```typescript
import { AsyncLocalStorage } from 'async_hooks';

const tenantStorage = new AsyncLocalStorage<string>();

export function getTenantId(): string {
    const tenantId = tenantStorage.getStore();
    if (!tenantId) {
        throw new Error('Tenant context not set');
    }
    return tenantId;
}

app.use((req, res, next) => {
    const tenantId = req.headers['x-tenant-id'] as string;
    tenantStorage.run(tenantId, () => {
        next();
    });
});
```

**Python/FastAPI with contextvars**:
```python
from contextvars import ContextVar

tenant_context: ContextVar[str] = ContextVar('tenant_id', default=None)

def get_tenant_id() -> str:
    tenant_id = tenant_context.get()
    if not tenant_id:
        raise ValueError("Tenant context not set")
    return tenant_id

@app.middleware("http")
async def tenant_middleware(request: Request, call_next):
    tenant_id = request.headers.get("X-Tenant-ID")
    if not tenant_id:
        return JSONResponse(status_code=400, content={"error": "X-Tenant-ID required"})
    
    token = tenant_context.set(tenant_id)
    try:
        response = await call_next(request)
    finally:
        tenant_context.reset(token)
    
    return response
```

---

### Propagation to Async Tasks

For background jobs and async operations:

**Kotlin/Spring Boot**:
```kotlin
@Service
class AsyncTaskService(
    private val taskExecutor: TaskExecutor
) {
    fun executeAsync(task: suspend () -> Unit) {
        val tenantId = TenantContextHolder.getTenantId()
        
        taskExecutor.execute {
            TenantContextHolder.setTenantId(tenantId)
            try {
                runBlocking { task() }
            } finally {
                TenantContextHolder.clear()
            }
        }
    }
}
```

---

### Propagation to Kafka Messages

For event-driven systems:

**Kotlin/Spring Boot**:
```kotlin
@Service
class EventPublisher(
    private val kafkaTemplate: KafkaTemplate<String, String>
) {
    fun publishEvent(event: DomainEvent) {
        val tenantId = TenantContextHolder.getTenantId()
        
        val message = ProducerRecord(
            "events",
            tenantId, // Use tenant ID as key for partitioning
            objectMapper.writeValueAsString(event)
        )
        
        // Add tenant ID to headers for consumer
        message.headers().add("X-Tenant-ID", tenantId.toByteArray())
        
        kafkaTemplate.send(message)
    }
}

@Service
class EventConsumer {
    @KafkaListener(topics = ["events"])
    fun consumeEvent(
        @Payload event: String,
        @Header("X-Tenant-ID") tenantId: String
    ) {
        TenantContextHolder.setTenantId(tenantId)
        try {
            // Process event
        } finally {
            TenantContextHolder.clear()
        }
    }
}
```

---

## Tenant Lifecycle Management

### Tenant Onboarding

**Steps**:
1. Create tenant record
2. Provision database/schema
3. Create initial admin user
4. Configure tenant settings
5. Send welcome email

**Implementation**:
```kotlin
@Service
class TenantOnboardingService(
    private val tenantRepository: TenantRepository,
    private val databaseProvisioner: DatabaseProvisioner,
    private val userService: UserService
) {
    @Transactional
    fun onboardTenant(request: OnboardingRequest): Tenant {
        // 1. Create tenant record
        val tenant = Tenant(
            id = UUID.randomUUID().toString(),
            name = request.companyName,
            plan = request.plan,
            createdAt = Instant.now()
        )
        tenantRepository.save(tenant)
        
        // 2. Provision database/schema
        databaseProvisioner.provisionSchema(tenant.id)
        
        // 3. Create initial admin user
        TenantContextHolder.setTenantId(tenant.id)
        try {
            userService.createAdminUser(
                email = request.adminEmail,
                name = request.adminName
            )
        } finally {
            TenantContextHolder.clear()
        }
        
        return tenant
    }
}
```

---

### Tenant Offboarding

**Steps**:
1. Notify tenant of deletion
2. Backup tenant data
3. Delete tenant data
4. Deprovision database/schema
5. Archive tenant record

**Implementation**:
```kotlin
@Service
class TenantOffboardingService(
    private val tenantRepository: TenantRepository,
    private val backupService: BackupService,
    private val databaseProvisioner: DatabaseProvisioner
) {
    @Transactional
    fun offboardTenant(tenantId: String) {
        val tenant = tenantRepository.findById(tenantId)
            ?: throw TenantNotFoundException()
        
        // 1. Backup tenant data
        backupService.backupTenant(tenantId)
        
        // 2. Delete tenant data
        TenantContextHolder.setTenantId(tenantId)
        try {
            // Delete all tenant data
            deleteAllTenantData()
        } finally {
            TenantContextHolder.clear()
        }
        
        // 3. Deprovision database/schema
        databaseProvisioner.deprovisionSchema(tenantId)
        
        // 4. Archive tenant record
        tenant.status = TenantStatus.ARCHIVED
        tenant.deletedAt = Instant.now()
        tenantRepository.save(tenant)
    }
}
```

---

## Security & Isolation

### Data Isolation Verification

**Checklist**:
- [ ] Every query filters by tenant ID
- [ ] No cross-tenant data leakage in APIs
- [ ] Tenant ID cannot be modified by user
- [ ] Tenant context validated on every request
- [ ] Audit logging for data access
- [ ] Regular security audits

### Row-Level Security (RLS)

PostgreSQL RLS provides database-level tenant isolation:

```sql
-- Enable RLS
ALTER TABLE users ENABLE ROW LEVEL SECURITY;

-- Create policy
CREATE POLICY tenant_isolation ON users
    USING (tenant_id = current_setting('app.current_tenant_id')::uuid);

-- Set tenant context
SET app.current_tenant_id = 'tenant-abc123';

-- Now queries automatically filter by tenant
SELECT * FROM users; -- Only returns users for tenant-abc123
```

**Kotlin/Spring Boot with RLS**:
```kotlin
@Service
class RLSDataSourceConfig(
    private val dataSource: DataSource
) {
    fun executeWithTenantContext(tenantId: String, block: () -> Unit) {
        dataSource.connection.use { connection ->
            connection.createStatement().use { stmt ->
                stmt.execute("SET app.current_tenant_id = '$tenantId'")
            }
            block()
        }
    }
}
```

---

## Performance Optimization

### Query Optimization

**Index Strategy**:
```sql
-- For shared schema model
CREATE INDEX idx_users_tenant_id ON users(tenant_id);
CREATE INDEX idx_users_tenant_email ON users(tenant_id, email);

-- For schema-per-tenant model
CREATE INDEX idx_users_email ON users(email);
```

### Connection Pooling

**Kotlin/Spring Boot**:
```kotlin
@Configuration
class DataSourceConfig {
    @Bean
    fun dataSource(): DataSource {
        val config = HikariConfig()
        config.jdbcUrl = "jdbc:postgresql://localhost/saas_db"
        config.username = "app_user"
        config.password = "password"
        config.maximumPoolSize = 20
        config.minimumIdle = 5
        config.connectionTimeout = 30000
        config.idleTimeout = 600000
        config.maxLifetime = 1800000
        
        return HikariDataSource(config)
    }
}
```

### Caching Strategy

**Tenant-Aware Caching**:
```kotlin
@Service
class CachedUserService(
    private val userRepository: UserRepository,
    private val cacheManager: CacheManager
) {
    @Cacheable(value = "users", key = "#tenantId + ':' + #userId")
    fun getUser(tenantId: String, userId: String): User {
        return userRepository.findByIdAndTenantId(userId, tenantId)
    }
    
    @CacheEvict(value = "users", key = "#tenantId + ':' + #userId")
    fun updateUser(tenantId: String, userId: String, user: User) {
        userRepository.save(user)
    }
}
```

---

## Language-Specific Implementations

### Kotlin/Spring Boot

See examples throughout this document. Key libraries:
- Spring Data JPA for data access
- Spring Security for authentication
- Spring Cloud for distributed systems

### TypeScript/Node.js

Key libraries:
- Express or Fastify for HTTP
- TypeORM or Prisma for data access
- jsonwebtoken for JWT handling

### Python/FastAPI

Key libraries:
- FastAPI for HTTP
- SQLAlchemy for data access
- PyJWT for JWT handling

### Go

Key libraries:
- Gin or Echo for HTTP
- GORM for data access
- jwt-go for JWT handling

---

## Related Resources

### Workspace Steering Rules
- [architecture-standards.md](../../.ai/control-sack/architecture-standards.md) - General architecture guidance
- [security-compliance.md](../../.ai/control-sack/security-compliance.md) - Security best practices
- [observability.md](../../.ai/control-sack/observability.md) - Monitoring multi-tenant systems

### Workspace Specs
- [enterprise-workspace-enhancement](.ai/specs/enterprise-workspace-enhancement/requirements.md) - Enterprise SaaS patterns
- [workspace-automation-workflows](.ai/specs/workspace-automation-workflows/requirements.md) - Project isolation patterns

### External Resources
- [Azure SaaS Tenancy Patterns](https://learn.microsoft.com/en-us/azure/azure-sql/database/saas-tenancy-app-design-patterns)
- [Bytebase Multi-Tenant Patterns](https://www.bytebase.com/blog/multi-tenant-database-architecture-patterns-explained/)
- [PostgreSQL Row-Level Security](https://www.postgresql.org/docs/current/ddl-rowsecurity.html)

---

## Summary

Choose your multi-tenancy model based on:
- **Shared Database, Shared Schema**: Early-stage, high tenant count, low security needs
- **Shared Database, Separate Schemas**: Mid-market, moderate security, 100-10,000 tenants
- **Database-Per-Tenant**: Enterprise, high security, <100 tenants, data residency needs
- **Hybrid**: Diverse customer base with different requirements

Implement tenant context propagation consistently across all layers, use appropriate routing strategies, and verify data isolation at every level.
