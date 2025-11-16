# Multi-Tenant Database Performance Optimization

## Overview

Performance optimization for multi-tenant databases requires careful attention to indexing, query patterns, connection management, and resource allocation. This guide covers optimization strategies for both schema-per-tenant and RLS architectures.

## Indexing Strategies

### RLS: Tenant ID Indexing

**Critical**: Every table with tenant_id MUST have an index:

```sql
-- Single column index
CREATE INDEX idx_users_tenant_id ON users(tenant_id);

-- Composite indexes (tenant_id first)
CREATE INDEX idx_users_tenant_email ON users(tenant_id, email);
CREATE INDEX idx_orders_tenant_created ON orders(tenant_id, created_at DESC);
CREATE INDEX idx_products_tenant_category ON products(tenant_id, category_id);
```

### Schema-Per-Tenant: Standard Indexing

```sql
-- No tenant_id needed in indexes
CREATE INDEX idx_users_email ON users(email);
CREATE INDEX idx_orders_created ON orders(created_at DESC);
CREATE INDEX idx_products_category ON products(category_id);
```

### Covering Indexes

Include frequently queried columns in indexes:

```sql
-- Covering index for common query
CREATE INDEX idx_users_tenant_email_name 
ON users(tenant_id, email) 
INCLUDE (name, created_at);

-- Query can be satisfied entirely from index
SELECT name, created_at 
FROM users 
WHERE tenant_id = ? AND email = ?;
```

### Partial Indexes

Index only relevant rows:

```sql
-- Index only active users
CREATE INDEX idx_active_users_tenant 
ON users(tenant_id, email) 
WHERE status = 'active';

-- Index only recent orders
CREATE INDEX idx_recent_orders_tenant 
ON orders(tenant_id, created_at) 
WHERE created_at > NOW() - INTERVAL '90 days';
```

## Query Optimization

### Analyze Query Plans

```sql
-- Explain query execution
EXPLAIN ANALYZE
SELECT * FROM users 
WHERE tenant_id = 'acme-uuid' 
AND email = 'user@example.com';

-- Look for:
-- - Index Scan (good) vs Seq Scan (bad)
-- - Actual time vs estimated time
-- - Rows returned vs rows scanned
```

### Optimize Common Queries

```kotlin
// ❌ BAD: N+1 query problem
fun getOrdersWithItems(tenantId: UUID): List<Order> {
    val orders = orderRepository.findByTenantId(tenantId)
    orders.forEach { order ->
        order.items = itemRepository.findByOrderId(order.id) // N queries
    }
    return orders
}

// ✅ GOOD: Single query with JOIN
fun getOrdersWithItems(tenantId: UUID): List<Order> {
    return jdbcTemplate.query("""
        SELECT o.*, i.*
        FROM orders o
        LEFT JOIN order_items i ON i.order_id = o.id
        WHERE o.tenant_id = ?
    """, tenantId) { rs ->
        // Map results
    }
}
```

### Use Prepared Statements

```kotlin
// Prepared statements are cached and reused
val users = jdbcTemplate.query(
    "SELECT * FROM users WHERE tenant_id = ? AND status = ?",
    arrayOf(tenantId, "active")
) { rs, _ -> mapUser(rs) }
```

## Connection Pooling Optimization

### HikariCP Configuration

```yaml
spring:
  datasource:
    hikari:
      # Pool sizing formula: connections = ((core_count * 2) + effective_spindle_count)
      maximum-pool-size: 20
      minimum-idle: 5
      
      # Timeouts
      connection-timeout: 30000      # 30 seconds
      idle-timeout: 600000           # 10 minutes
      max-lifetime: 1800000          # 30 minutes
      
      # Performance
      leak-detection-threshold: 60000  # 60 seconds
      
      # Validation
      connection-test-query: SELECT 1
      validation-timeout: 3000
```

### Monitor Pool Metrics

```kotlin
@Component
class PoolMetricsCollector(
    private val dataSource: DataSource,
    private val meterRegistry: MeterRegistry
) {
    
    @PostConstruct
    fun registerMetrics() {
        if (dataSource is HikariDataSource) {
            val poolMXBean = dataSource.hikariPoolMXBean
            
            Gauge.builder("hikari.connections.active", poolMXBean) { 
                it.activeConnections.toDouble() 
            }.register(meterRegistry)
            
            Gauge.builder("hikari.connections.idle", poolMXBean) { 
                it.idleConnections.toDouble() 
            }.register(meterRegistry)
            
            Gauge.builder("hikari.connections.waiting", poolMXBean) { 
                it.threadsAwaitingConnection.toDouble() 
            }.register(meterRegistry)
        }
    }
}
```

## Caching Strategies

### Application-Level Caching

```kotlin
@Service
class UserService(
    private val userRepository: UserRepository,
    private val cacheManager: CacheManager
) {
    
    @Cacheable("users", key = "#tenantId + ':' + #email")
    fun findByEmail(tenantId: UUID, email: String): User? {
        return userRepository.findByTenantIdAndEmail(tenantId, email)
    }
    
    @CacheEvict("users", key = "#user.tenantId + ':' + #user.email")
    fun updateUser(user: User): User {
        return userRepository.save(user)
    }
}
```

### Redis Caching Configuration

```yaml
spring:
  cache:
    type: redis
    redis:
      time-to-live: 600000  # 10 minutes
      cache-null-values: false
      
  redis:
    host: localhost
    port: 6379
    password: ${REDIS_PASSWORD}
    lettuce:
      pool:
        max-active: 8
        max-idle: 8
        min-idle: 2
```

### Query Result Caching

```sql
-- PostgreSQL shared_buffers (in postgresql.conf)
shared_buffers = 4GB  # 25% of RAM

-- Effective cache size
effective_cache_size = 12GB  # 75% of RAM
```

## Partitioning

### Range Partitioning by Date

```sql
-- Create partitioned table
CREATE TABLE orders (
    id UUID,
    tenant_id UUID NOT NULL,
    amount DECIMAL(10,2),
    created_at TIMESTAMP NOT NULL,
    PRIMARY KEY (id, created_at)
) PARTITION BY RANGE (created_at);

-- Create monthly partitions
CREATE TABLE orders_2024_01 PARTITION OF orders
    FOR VALUES FROM ('2024-01-01') TO ('2024-02-01');

CREATE TABLE orders_2024_02 PARTITION OF orders
    FOR VALUES FROM ('2024-02-01') TO ('2024-03-01');

-- Indexes on partitions
CREATE INDEX idx_orders_2024_01_tenant ON orders_2024_01(tenant_id);
CREATE INDEX idx_orders_2024_02_tenant ON orders_2024_02(tenant_id);
```

### List Partitioning by Tenant (Large Tenants)

```sql
-- Partition by tenant for very large tenants
CREATE TABLE orders (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    amount DECIMAL(10,2),
    created_at TIMESTAMP
) PARTITION BY LIST (tenant_id);

-- Dedicated partition for large tenant
CREATE TABLE orders_tenant_acme PARTITION OF orders
    FOR VALUES IN ('acme-uuid');

-- Default partition for other tenants
CREATE TABLE orders_default PARTITION OF orders DEFAULT;
```

## Vacuum and Maintenance

### Autovacuum Configuration

```sql
-- postgresql.conf
autovacuum = on
autovacuum_max_workers = 4
autovacuum_naptime = 60s

-- Per-table settings for high-churn tables
ALTER TABLE users SET (
    autovacuum_vacuum_scale_factor = 0.05,
    autovacuum_analyze_scale_factor = 0.02
);
```

### Manual Vacuum

```kotlin
@Component
class DatabaseMaintenanceJob(
    private val jdbcTemplate: JdbcTemplate
) {
    
    @Scheduled(cron = "0 0 3 * * SUN") // Weekly on Sunday at 3 AM
    fun vacuumAnalyze() {
        val tables = listOf("users", "orders", "products")
        
        tables.forEach { table ->
            try {
                jdbcTemplate.execute("VACUUM ANALYZE $table")
                logger.info("Vacuumed table: {}", table)
            } catch (e: Exception) {
                logger.error("Failed to vacuum table: {}", table, e)
            }
        }
    }
}
```

## Monitoring and Alerting

### Slow Query Logging

```sql
-- postgresql.conf
log_min_duration_statement = 1000  # Log queries > 1 second
log_line_prefix = '%t [%p]: [%l-1] user=%u,db=%d,app=%a,client=%h '
log_statement = 'none'
log_duration = off
```

### Query Performance Monitoring

```kotlin
@Aspect
@Component
class QueryPerformanceAspect(
    private val meterRegistry: MeterRegistry
) {
    
    @Around("execution(* com.example.repository.*.*(..))")
    fun monitorQuery(joinPoint: ProceedingJoinPoint): Any? {
        val timer = Timer.start(meterRegistry)
        
        return try {
            joinPoint.proceed()
        } finally {
            timer.stop(Timer.builder("database.query")
                .tag("method", joinPoint.signature.name)
                .tag("tenant", TenantContext.getTenantId().toString())
                .register(meterRegistry))
        }
    }
}
```

### Database Metrics

```kotlin
@Component
class DatabaseMetricsCollector(
    private val jdbcTemplate: JdbcTemplate,
    private val meterRegistry: MeterRegistry
) {
    
    @Scheduled(fixedRate = 60000) // Every minute
    fun collectMetrics() {
        // Connection count
        val connections = jdbcTemplate.queryForObject(
            "SELECT count(*) FROM pg_stat_activity",
            Int::class.java
        ) ?: 0
        
        meterRegistry.gauge("database.connections", connections)
        
        // Cache hit ratio
        val cacheHitRatio = jdbcTemplate.queryForObject("""
            SELECT 
                sum(blks_hit) / nullif(sum(blks_hit + blks_read), 0) as ratio
            FROM pg_stat_database
        """, Double::class.java) ?: 0.0
        
        meterRegistry.gauge("database.cache_hit_ratio", cacheHitRatio)
        
        // Table sizes
        val tableSizes = jdbcTemplate.query("""
            SELECT 
                schemaname,
                tablename,
                pg_total_relation_size(schemaname||'.'||tablename) as size
            FROM pg_tables
            WHERE schemaname LIKE 'tenant_%'
        """) { rs, _ ->
            Triple(
                rs.getString("schemaname"),
                rs.getString("tablename"),
                rs.getLong("size")
            )
        }
        
        tableSizes.forEach { (schema, table, size) ->
            meterRegistry.gauge(
                "database.table_size",
                listOf(Tag.of("schema", schema), Tag.of("table", table)),
                size
            )
        }
    }
}
```

## Resource Limits Per Tenant

### Connection Limits

```sql
-- Create role per tenant with connection limit
CREATE ROLE tenant_acme_role WITH LOGIN PASSWORD 'password' CONNECTION LIMIT 10;

-- Grant schema access
GRANT USAGE ON SCHEMA tenant_acme TO tenant_acme_role;
GRANT ALL ON ALL TABLES IN SCHEMA tenant_acme TO tenant_acme_role;
```

### Query Timeout

```kotlin
// Set statement timeout per tenant
@Aspect
@Component
class TenantResourceLimitAspect(
    private val entityManager: EntityManager,
    private val tenantConfigRepository: TenantConfigRepository
) {
    
    @Before("@annotation(org.springframework.transaction.annotation.Transactional)")
    fun setResourceLimits() {
        val tenantId = TenantContext.getTenantId()
        val config = tenantConfigRepository.findByTenantId(tenantId)
        
        // Set query timeout based on tenant plan
        val timeoutMs = when (config.plan) {
            TenantPlan.FREE -> 5000      // 5 seconds
            TenantPlan.BASIC -> 15000    // 15 seconds
            TenantPlan.PREMIUM -> 30000  // 30 seconds
            else -> 10000
        }
        
        entityManager.createNativeQuery("SET statement_timeout = $timeoutMs")
            .executeUpdate()
    }
}
```

## Best Practices

1. **Index tenant_id**: Always index tenant_id column (RLS)
2. **Use Composite Indexes**: Put tenant_id first in composite indexes
3. **Monitor Slow Queries**: Log and alert on queries > 1 second
4. **Connection Pooling**: Use PgBouncer for multi-tenant apps
5. **Cache Frequently**: Cache hot data at application level
6. **Partition Large Tables**: Use partitioning for tables > 10M rows
7. **Regular Vacuum**: Schedule regular VACUUM ANALYZE
8. **Limit Result Sets**: Always use LIMIT and pagination
9. **Avoid N+1 Queries**: Use JOINs or batch loading
10. **Monitor Metrics**: Track connection count, cache hit ratio, query time

## Performance Checklist

- [ ] All tables with tenant_id have indexes
- [ ] Composite indexes have tenant_id first
- [ ] Connection pool sized appropriately
- [ ] Slow query logging enabled
- [ ] Caching configured for hot data
- [ ] Autovacuum configured
- [ ] Query performance monitored
- [ ] Resource limits per tenant
- [ ] Partitioning for large tables
- [ ] Regular performance testing

## References

- [PostgreSQL Performance Tuning](https://www.postgresql.org/docs/16/performance-tips.html)
- [HikariCP Configuration](https://github.com/brettwooldridge/HikariCP#configuration-knobs-baby)
- [PostgreSQL Partitioning](https://www.postgresql.org/docs/16/ddl-partitioning.html)
- [Last9: PostgreSQL Performance Guide](https://last9.io/blog/postgresql-performance/)
