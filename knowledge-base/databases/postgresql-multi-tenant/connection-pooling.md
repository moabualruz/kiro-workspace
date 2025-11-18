# Connection Pooling for Multi-Tenant Applications

## Overview

Connection pooling is critical for multi-tenant applications to efficiently manage database connections across potentially thousands of tenants. PgBouncer is the industry-standard connection pooler for PostgreSQL, providing lightweight connection management with minimal overhead.

## Why Connection Pooling Matters

### Without Connection Pooling

- Each application request creates a new PostgreSQL connection
- Connection creation is expensive (~10-50ms overhead)
- PostgreSQL has limited connection capacity (~100-200 connections)
- With 1000 concurrent users, you'd need 1000 database connections
- Database becomes overwhelmed and performance degrades

### With Connection Pooling

- Application maintains a pool of reusable connections
- Connections are shared across requests
- Reduced connection overhead
- Better resource utilization
- Supports thousands of concurrent users with ~20-50 database connections

## PgBouncer Architecture

```
Application (1000 clients) → PgBouncer (20 pooled connections) → PostgreSQL
```

PgBouncer sits between your application and PostgreSQL, multiplexing many client connections onto a smaller number of database connections.

## PgBouncer Pooling Modes

### 1. Session Pooling (Default)

Connection assigned to client for entire session:

```ini
pool_mode = session
```

**Characteristics:**

- Connection assigned when client connects
- Released when client disconnects
- Supports all PostgreSQL features (prepared statements, LISTEN/NOTIFY, etc.)
- Lower connection reuse (one connection per client session)

**Use Case:** Applications that need full PostgreSQL feature support

### 2. Transaction Pooling (Recommended for Multi-Tenant)

Connection assigned only for duration of a transaction:

```ini
pool_mode = transaction
```

**Characteristics:**

- Connection assigned at BEGIN
- Released at COMMIT/ROLLBACK
- Higher connection reuse
- Does not support: prepared statements, LISTEN/NOTIFY, advisory locks
- **Best for multi-tenant SaaS applications**

**Use Case:** Web applications with short-lived transactions

### 3. Statement Pooling (Aggressive)

Connection returned after each statement:

```ini
pool_mode = statement
```

**Characteristics:**

- Highest connection reuse
- Very restrictive (no transactions, no prepared statements)
- Rarely used in practice

**Use Case:** Simple read-only queries

## PgBouncer Configuration

### Basic Configuration

```ini
# /etc/pgbouncer/pgbouncer.ini

[databases]
myapp = host=localhost port=5432 dbname=myapp

[pgbouncer]
# Listen on all interfaces
listen_addr = *
listen_port = 6432

# Authentication
auth_type = md5
auth_file = /etc/pgbouncer/userlist.txt

# Pooling mode
pool_mode = transaction

# Connection limits
max_client_conn = 1000
default_pool_size = 20
min_pool_size = 5
reserve_pool_size = 5
reserve_pool_timeout = 3

# Timeouts
server_idle_timeout = 600
server_lifetime = 3600
server_connect_timeout = 15
query_timeout = 0
query_wait_timeout = 120

# Logging
log_connections = 1
log_disconnections = 1
log_pooler_errors = 1

# Admin
admin_users = pgbouncer_admin
stats_users = pgbouncer_stats
```

### User Authentication File

```
# /etc/pgbouncer/userlist.txt
"app_user" "md5<hash>"
"pgbouncer_admin" "md5<hash>"
```

Generate password hash:

```bash
echo -n "passwordapp_user" | md5sum
```

## Multi-Tenant Configuration Strategies

### Strategy 1: Single Database, Schema-Per-Tenant

All tenants share one database, isolated by schemas:

```ini
[databases]
myapp = host=localhost port=5432 dbname=myapp

[pgbouncer]
pool_mode = transaction
default_pool_size = 20
max_client_conn = 10000
```

**Application sets search_path per transaction:**

```kotlin
connection.createStatement().use { statement ->
    statement.execute("SET search_path TO tenant_acme, public")
}
```

**Pros:**

- Simple configuration
- Efficient connection sharing
- Works well with transaction pooling

**Cons:**

- All tenants share same connection pool
- No per-tenant connection limits

### Strategy 2: Database-Per-Tenant

Each tenant has their own database:

```ini
[databases]
tenant_acme = host=localhost port=5432 dbname=tenant_acme
tenant_globex = host=localhost port=5432 dbname=tenant_globex
tenant_initech = host=localhost port=5432 dbname=tenant_initech

[pgbouncer]
pool_mode = transaction
default_pool_size = 5  # Per database
max_client_conn = 10000
```

**Pros:**

- Strong isolation
- Per-tenant connection limits
- Easy to backup/restore individual tenants

**Cons:**

- Configuration complexity (one entry per tenant)
- Less efficient connection sharing
- Requires dynamic configuration updates

### Strategy 3: Wildcard Database Routing

Use wildcard to route to tenant databases dynamically:

```ini
[databases]
* = host=localhost port=5432 dbname=$1

[pgbouncer]
pool_mode = transaction
default_pool_size = 5
max_client_conn = 10000
```

Application connects to database named after tenant:

```kotlin
val dataSource = HikariDataSource().apply {
    jdbcUrl = "jdbc:postgresql://pgbouncer:6432/tenant_${tenantId}"
    username = "app_user"
    password = "password"
}
```

**Pros:**

- No configuration per tenant
- Automatic routing
- Per-tenant connection pools

**Cons:**

- Requires database-per-tenant architecture
- More complex application logic

## Spring Boot Integration

### HikariCP Configuration

```yaml
# application.yml
spring:
  datasource:
    # Connect to PgBouncer instead of PostgreSQL directly
    url: jdbc:postgresql://pgbouncer:6432/myapp
    username: app_user
    password: ${DB_PASSWORD}
    
    hikari:
      # Application-side connection pool
      maximum-pool-size: 20
      minimum-idle: 5
      connection-timeout: 30000
      idle-timeout: 600000
      max-lifetime: 1800000
      
      # Connection test query
      connection-test-query: SELECT 1
      
      # Pool name for monitoring
      pool-name: HikariPool-MultiTenant
```

### Connection Pool Sizing

```kotlin
// Calculate optimal pool size
fun calculatePoolSize(
    numberOfTenants: Int,
    avgConcurrentRequestsPerTenant: Int,
    avgTransactionDurationMs: Int
): Int {
    // Formula: (concurrent requests * transaction duration) / 1000
    val totalConcurrentRequests = numberOfTenants * avgConcurrentRequestsPerTenant
    val poolSize = (totalConcurrentRequests * avgTransactionDurationMs) / 1000
    
    // Add 20% buffer
    return (poolSize * 1.2).toInt().coerceIn(10, 100)
}

// Example:
// 100 tenants, 5 concurrent requests each, 100ms transactions
// = (100 * 5 * 100) / 1000 = 50 connections
// With 20% buffer = 60 connections
```

### Monitoring Connection Pool

```kotlin
@Component
class ConnectionPoolMonitor(
    private val dataSource: DataSource
) {
    
    @Scheduled(fixedRate = 60000) // Every minute
    fun logPoolMetrics() {
        if (dataSource is HikariDataSource) {
            val poolStats = dataSource.hikariPoolMXBean
            
            logger.info("""
                Connection Pool Stats:
                - Active: ${poolStats.activeConnections}
                - Idle: ${poolStats.idleConnections}
                - Total: ${poolStats.totalConnections}
                - Waiting: ${poolStats.threadsAwaitingConnection}
            """.trimIndent())
            
            // Alert if pool is exhausted
            if (poolStats.threadsAwaitingConnection > 0) {
                logger.warn("Connection pool exhausted! {} threads waiting", 
                    poolStats.threadsAwaitingConnection)
            }
        }
    }
}
```

## PgBouncer Monitoring

### Admin Console

Connect to PgBouncer admin console:

```bash
psql -h localhost -p 6432 -U pgbouncer_admin pgbouncer
```

### Useful Commands

```sql
-- Show pool statistics
SHOW POOLS;

-- Show client connections
SHOW CLIENTS;

-- Show server connections
SHOW SERVERS;

-- Show configuration
SHOW CONFIG;

-- Show statistics
SHOW STATS;

-- Reload configuration
RELOAD;

-- Pause all connections
PAUSE;

-- Resume connections
RESUME;
```

### Key Metrics to Monitor

```sql
-- Pool utilization
SHOW POOLS;
-- Look at: cl_active, cl_waiting, sv_active, sv_idle

-- Connection wait time
SHOW STATS;
-- Look at: avg_wait_time, max_wait_time

-- Query duration
SHOW STATS;
-- Look at: avg_query_time, avg_query_count
```

### Prometheus Exporter

Use `pgbouncer_exporter` for Prometheus metrics:

```yaml
# docker-compose.yml
services:
  pgbouncer-exporter:
    image: prometheuscommunity/pgbouncer-exporter:latest
    environment:
      - PGBOUNCER_EXPORTER_HOST=pgbouncer
      - PGBOUNCER_EXPORTER_PORT=6432
      - PGBOUNCER_EXPORTER_USER=pgbouncer_stats
      - PGBOUNCER_EXPORTER_PASSWORD=${PGBOUNCER_PASSWORD}
    ports:
      - "9127:9127"
```

## Performance Tuning

### 1. Right-Size Connection Pools

```ini
# PgBouncer side
default_pool_size = 20      # Connections per database
max_client_conn = 10000     # Total client connections
reserve_pool_size = 5       # Emergency reserve

# Application side (HikariCP)
maximum-pool-size: 20       # Match PgBouncer pool size
minimum-idle: 5
```

### 2. Optimize Timeouts

```ini
# Server timeouts
server_idle_timeout = 600        # 10 minutes
server_lifetime = 3600           # 1 hour
server_connect_timeout = 15      # 15 seconds

# Client timeouts
query_timeout = 0                # No limit (handle in app)
query_wait_timeout = 120         # 2 minutes max wait
client_idle_timeout = 0          # No limit
```

### 3. Use Transaction Pooling

```ini
pool_mode = transaction
```

This provides the best connection reuse for web applications.

### 4. Monitor and Alert

```kotlin
@Component
class PgBouncerHealthCheck : HealthIndicator {
    
    override fun health(): Health {
        try {
            // Check PgBouncer connectivity
            val stats = queryPgBouncerStats()
            
            // Check for warning conditions
            if (stats.waitingClients > 10) {
                return Health.down()
                    .withDetail("waiting_clients", stats.waitingClients)
                    .build()
            }
            
            if (stats.avgWaitTime > 1000) {
                return Health.degraded()
                    .withDetail("avg_wait_time_ms", stats.avgWaitTime)
                    .build()
            }
            
            return Health.up()
                .withDetail("active_connections", stats.activeConnections)
                .withDetail("idle_connections", stats.idleConnections)
                .build()
                
        } catch (e: Exception) {
            return Health.down(e).build()
        }
    }
}
```

## Common Issues and Solutions

### Issue 1: Connection Pool Exhaustion

**Symptoms:**

- Clients waiting for connections
- `query_wait_timeout` errors
- Slow response times

**Solutions:**

```ini
# Increase pool size
default_pool_size = 30

# Increase reserve pool
reserve_pool_size = 10

# Or reduce client connections
max_client_conn = 5000
```

### Issue 2: Prepared Statement Errors

**Symptoms:**

- "prepared statement does not exist" errors

**Cause:**

- Using transaction pooling with prepared statements

**Solution:**

```kotlin
// Disable prepared statements in JDBC
val dataSource = HikariDataSource().apply {
    jdbcUrl = "jdbc:postgresql://pgbouncer:6432/myapp?prepareThreshold=0"
}
```

### Issue 3: Long-Running Transactions

**Symptoms:**

- Connections held for long periods
- Pool starvation

**Solution:**

```ini
# Set query timeout
query_timeout = 30  # 30 seconds

# Monitor long transactions
log_stats = 1
stats_period = 60
```

```kotlin
// Application-side timeout
@Transactional(timeout = 30)
fun processOrder(order: Order) {
    // Transaction must complete within 30 seconds
}
```

## High Availability Setup

### Multiple PgBouncer Instances

```yaml
# docker-compose.yml
services:
  pgbouncer-1:
    image: pgbouncer/pgbouncer:latest
    volumes:
      - ./pgbouncer.ini:/etc/pgbouncer/pgbouncer.ini
    ports:
      - "6432:6432"
      
  pgbouncer-2:
    image: pgbouncer/pgbouncer:latest
    volumes:
      - ./pgbouncer.ini:/etc/pgbouncer/pgbouncer.ini
    ports:
      - "6433:6432"
      
  # Load balancer
  haproxy:
    image: haproxy:latest
    volumes:
      - ./haproxy.cfg:/usr/local/etc/haproxy/haproxy.cfg
    ports:
      - "5432:5432"
```

### HAProxy Configuration

```
# haproxy.cfg
frontend postgres
    bind *:5432
    mode tcp
    default_backend pgbouncer_pool

backend pgbouncer_pool
    mode tcp
    balance roundrobin
    option tcp-check
    server pgbouncer1 pgbouncer-1:6432 check
    server pgbouncer2 pgbouncer-2:6432 check
```

## Best Practices

### 1. Use Transaction Pooling

For web applications, transaction pooling provides the best balance of features and performance.

### 2. Monitor Pool Metrics

Set up monitoring and alerting for:

- Pool utilization (> 80% = warning)
- Waiting clients (> 0 = investigate)
- Average wait time (> 100ms = warning)

### 3. Size Pools Appropriately

```
PgBouncer pool size = (PostgreSQL max_connections - reserved) / number of databases
Application pool size = PgBouncer pool size
```

### 4. Use Connection Validation

```yaml
spring:
  datasource:
    hikari:
      connection-test-query: SELECT 1
      validation-timeout: 3000
```

### 5. Handle Connection Errors Gracefully

```kotlin
@Retryable(
    value = [SQLException::class],
    maxAttempts = 3,
    backoff = Backoff(delay = 1000)
)
fun executeQuery() {
    // Query logic
}
```

## References

- [PgBouncer Documentation](https://www.pgbouncer.org/)
- [HikariCP Configuration](https://github.com/brettwooldridge/HikariCP#configuration-knobs-baby)
- [Cloudflare: Performance Isolation in Multi-Tenant Database](https://blog.cloudflare.com/performance-isolation-in-a-multi-tenant-database-environment/)
- [Crunchy Data: Running Multiple PgBouncers](https://www.crunchydata.com/blog/postgres-at-scale-running-multiple-pgbouncers)
