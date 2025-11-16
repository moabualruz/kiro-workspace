# Cross-Tenant Queries and Reporting

## Overview

Cross-tenant queries aggregate or analyze data across multiple tenants for reporting, analytics, and administrative purposes. The approach differs significantly between schema-per-tenant and RLS architectures.

## Use Cases

- **Platform Analytics**: Total users, revenue, usage metrics across all tenants
- **Comparative Reports**: Benchmark tenant performance against averages
- **Admin Dashboards**: System-wide health and activity monitoring
- **Billing Aggregation**: Calculate total platform revenue
- **Compliance Reporting**: Audit logs across all tenants
- **Data Science**: ML models trained on aggregated anonymized data

## Cross-Tenant Queries with RLS

### Advantages

RLS makes cross-tenant queries straightforward since all data is in one schema:

```sql
-- Simple aggregation across all tenants
SELECT 
    tenant_id,
    COUNT(*) as user_count,
    AVG(login_count) as avg_logins
FROM users
GROUP BY tenant_id;

-- Platform-wide metrics
SELECT 
    COUNT(DISTINCT tenant_id) as total_tenants,
    COUNT(*) as total_users,
    SUM(storage_used_bytes) as total_storage
FROM users;
```

### Bypassing RLS for Admin Queries

Create a dedicated admin role that bypasses RLS:

```sql
-- Create admin role with BYPASSRLS
CREATE ROLE platform_admin WITH BYPASSRLS LOGIN PASSWORD 'secure_password';

-- Grant necessary permissions
GRANT SELECT ON ALL TABLES IN SCHEMA public TO platform_admin;
```

```kotlin
// AdminReportingService.kt
@Service
class AdminReportingService(
    @Qualifier("adminDataSource") private val adminDataSource: DataSource
) {
    
    fun getTenantStatistics(): List<TenantStats> {
        // Use admin datasource that bypasses RLS
        return jdbcTemplate.query("""
            SELECT 
                tenant_id,
                COUNT(*) as user_count,
                SUM(storage_used_bytes) as storage_used,
                MAX(last_login_at) as last_activity
            FROM users
            GROUP BY tenant_id
            ORDER BY user_count DESC
        """) { rs, _ ->
            TenantStats(
                tenantId = UUID.fromString(rs.getString("tenant_id")),
                userCount = rs.getInt("user_count"),
                storageUsed = rs.getLong("storage_used"),
                lastActivity = rs.getTimestamp("last_activity").toInstant()
            )
        }
    }
}
```

### Configuration for Admin DataSource

```kotlin
// AdminDataSourceConfig.kt
@Configuration
class AdminDataSourceConfig {
    
    @Bean
    @ConfigurationProperties("spring.datasource.admin")
    fun adminDataSource(): DataSource {
        return DataSourceBuilder.create().build()
    }
    
    @Bean
    fun adminJdbcTemplate(
        @Qualifier("adminDataSource") adminDataSource: DataSource
    ): JdbcTemplate {
        return JdbcTemplate(adminDataSource)
    }
}
```

```yaml
# application.yml
spring:
  datasource:
    # Regular application datasource
    url: jdbc:postgresql://localhost:5432/myapp
    username: app_user
    password: ${DB_PASSWORD}
    
    # Admin datasource with BYPASSRLS role
    admin:
      url: jdbc:postgresql://localhost:5432/myapp
      username: platform_admin
      password: ${ADMIN_DB_PASSWORD}
```

## Cross-Tenant Queries with Schema-Per-Tenant

### Challenges

Schema-per-tenant requires querying multiple schemas, which is more complex:

```sql
-- ❌ Cannot do this easily
SELECT COUNT(*) FROM users; -- Which schema?

-- ✅ Must query each schema explicitly
SELECT COUNT(*) FROM tenant_acme.users
UNION ALL
SELECT COUNT(*) FROM tenant_globex.users
UNION ALL
SELECT COUNT(*) FROM tenant_initech.users;
```

### Strategy 1: Dynamic SQL Generation

Generate queries dynamically for all tenant schemas:

```kotlin
// CrossTenantQueryService.kt
@Service
class CrossTenantQueryService(
    private val jdbcTemplate: JdbcTemplate,
    private val tenantRepository: TenantRepository
) {
    
    fun getTotalUserCount(): Long {
        val tenants = tenantRepository.findAllActive()
        
        // Build UNION ALL query for all tenant schemas
        val query = tenants.joinToString(" UNION ALL ") { tenant ->
            val schemaName = "tenant_${tenant.id.toString().replace("-", "_")}"
            "SELECT COUNT(*) as count FROM $schemaName.users"
        }
        
        // Execute and sum results
        return jdbcTemplate.query(query) { rs, _ ->
            rs.getLong("count")
        }.sum()
    }
    
    fun getTenantStatistics(): List<TenantStats> {
        val tenants = tenantRepository.findAllActive()
        
        return tenants.map { tenant ->
            val schemaName = "tenant_${tenant.id.toString().replace("-", "_")}"
            
            jdbcTemplate.queryForObject("""
                SELECT 
                    COUNT(*) as user_count,
                    SUM(storage_used_bytes) as storage_used,
                    MAX(last_login_at) as last_activity
                FROM $schemaName.users
            """) { rs, _ ->
                TenantStats(
                    tenantId = tenant.id,
                    userCount = rs.getInt("user_count"),
                    storageUsed = rs.getLong("storage_used"),
                    lastActivity = rs.getTimestamp("last_activity")?.toInstant()
                )
            }!!
        }
    }
}
```

### Strategy 2: Materialized Views

Create materialized views that aggregate data from all schemas:

```sql
-- Create materialized view for platform statistics
CREATE MATERIALIZED VIEW platform_stats AS
SELECT 'acme' as tenant_slug, COUNT(*) as user_count FROM tenant_acme.users
UNION ALL
SELECT 'globex' as tenant_slug, COUNT(*) as user_count FROM tenant_globex.users
UNION ALL
SELECT 'initech' as tenant_slug, COUNT(*) as user_count FROM tenant_initech.users;

-- Create index
CREATE INDEX idx_platform_stats_tenant ON platform_stats(tenant_slug);

-- Refresh periodically
REFRESH MATERIALIZED VIEW CONCURRENTLY platform_stats;
```

```kotlin
// Scheduled refresh job
@Component
class MaterializedViewRefreshJob(
    private val jdbcTemplate: JdbcTemplate
) {
    
    @Scheduled(cron = "0 */15 * * * *") // Every 15 minutes
    fun refreshPlatformStats() {
        jdbcTemplate.execute("REFRESH MATERIALIZED VIEW CONCURRENTLY platform_stats")
        logger.info("Refreshed platform_stats materialized view")
    }
}
```

### Strategy 3: Separate Analytics Schema

Maintain a separate analytics schema with aggregated data:

```sql
-- Create analytics schema
CREATE SCHEMA analytics;

-- Create aggregation tables
CREATE TABLE analytics.tenant_daily_stats (
    tenant_id UUID NOT NULL,
    date DATE NOT NULL,
    user_count INTEGER,
    active_users INTEGER,
    storage_used_bytes BIGINT,
    api_requests INTEGER,
    PRIMARY KEY (tenant_id, date)
);

CREATE INDEX idx_tenant_daily_stats_date ON analytics.tenant_daily_stats(date);
```

```kotlin
// Analytics aggregation job
@Component
class AnalyticsAggregationJob(
    private val jdbcTemplate: JdbcTemplate,
    private val tenantRepository: TenantRepository
) {
    
    @Scheduled(cron = "0 0 1 * * *") // Daily at 1 AM
    fun aggregateDailyStats() {
        val yesterday = LocalDate.now().minusDays(1)
        val tenants = tenantRepository.findAllActive()
        
        tenants.forEach { tenant ->
            try {
                val stats = calculateDailyStats(tenant.id, yesterday)
                saveToAnalyticsSchema(stats)
            } catch (e: Exception) {
                logger.error("Failed to aggregate stats for tenant {}", tenant.id, e)
            }
        }
    }
    
    private fun calculateDailyStats(tenantId: UUID, date: LocalDate): TenantDailyStats {
        val schemaName = "tenant_${tenantId.toString().replace("-", "_")}"
        
        return jdbcTemplate.queryForObject("""
            SELECT 
                COUNT(*) as user_count,
                COUNT(*) FILTER (WHERE last_login_at::date = :date) as active_users,
                SUM(storage_used_bytes) as storage_used,
                (SELECT COUNT(*) FROM $schemaName.api_logs WHERE created_at::date = :date) as api_requests
            FROM $schemaName.users
        """, mapOf("date" to date)) { rs, _ ->
            TenantDailyStats(
                tenantId = tenantId,
                date = date,
                userCount = rs.getInt("user_count"),
                activeUsers = rs.getInt("active_users"),
                storageUsed = rs.getLong("storage_used"),
                apiRequests = rs.getInt("api_requests")
            )
        }!!
    }
    
    private fun saveToAnalyticsSchema(stats: TenantDailyStats) {
        jdbcTemplate.update("""
            INSERT INTO analytics.tenant_daily_stats 
            (tenant_id, date, user_count, active_users, storage_used_bytes, api_requests)
            VALUES (:tenantId, :date, :userCount, :activeUsers, :storageUsed, :apiRequests)
            ON CONFLICT (tenant_id, date) DO UPDATE SET
                user_count = EXCLUDED.user_count,
                active_users = EXCLUDED.active_users,
                storage_used_bytes = EXCLUDED.storage_used_bytes,
                api_requests = EXCLUDED.api_requests
        """, mapOf(
            "tenantId" to stats.tenantId,
            "date" to stats.date,
            "userCount" to stats.userCount,
            "activeUsers" to stats.activeUsers,
            "storageUsed" to stats.storageUsed,
            "apiRequests" to stats.apiRequests
        ))
    }
}
```

### Strategy 4: Foreign Data Wrappers (FDW)

For database-per-tenant, use PostgreSQL Foreign Data Wrappers:

```sql
-- Install postgres_fdw extension
CREATE EXTENSION IF NOT EXISTS postgres_fdw;

-- Create foreign server for each tenant database
CREATE SERVER tenant_acme_server
    FOREIGN DATA WRAPPER postgres_fdw
    OPTIONS (host 'localhost', port '5432', dbname 'tenant_acme');

CREATE SERVER tenant_globex_server
    FOREIGN DATA WRAPPER postgres_fdw
    OPTIONS (host 'localhost', port '5432', dbname 'tenant_globex');

-- Create user mapping
CREATE USER MAPPING FOR platform_admin
    SERVER tenant_acme_server
    OPTIONS (user 'app_user', password 'password');

-- Import foreign schema
IMPORT FOREIGN SCHEMA public
    FROM SERVER tenant_acme_server
    INTO analytics;

-- Now query across databases
SELECT 
    'acme' as tenant,
    COUNT(*) as user_count
FROM analytics.users_acme
UNION ALL
SELECT 
    'globex' as tenant,
    COUNT(*) as user_count
FROM analytics.users_globex;
```

## Reporting Patterns

### Pattern 1: Real-Time Aggregation

Query all tenants in real-time (suitable for small tenant counts):

```kotlin
@RestController
@RequestMapping("/api/admin/reports")
class AdminReportController(
    private val crossTenantQueryService: CrossTenantQueryService
) {
    
    @GetMapping("/platform-stats")
    fun getPlatformStats(): PlatformStats {
        return PlatformStats(
            totalTenants = crossTenantQueryService.getTotalTenantCount(),
            totalUsers = crossTenantQueryService.getTotalUserCount(),
            totalStorage = crossTenantQueryService.getTotalStorageUsed(),
            activeToday = crossTenantQueryService.getActiveUsersToday()
        )
    }
}
```

### Pattern 2: Pre-Aggregated Reports

Use pre-computed aggregations (suitable for large tenant counts):

```kotlin
@RestController
@RequestMapping("/api/admin/reports")
class AdminReportController(
    private val analyticsRepository: AnalyticsRepository
) {
    
    @GetMapping("/platform-stats")
    fun getPlatformStats(@RequestParam date: LocalDate): PlatformStats {
        // Query pre-aggregated data from analytics schema
        return analyticsRepository.getPlatformStatsForDate(date)
    }
    
    @GetMapping("/tenant-comparison")
    fun getTenantComparison(
        @RequestParam startDate: LocalDate,
        @RequestParam endDate: LocalDate
    ): List<TenantComparison> {
        return analyticsRepository.getTenantComparison(startDate, endDate)
    }
}
```

### Pattern 3: Async Report Generation

Generate reports asynchronously for complex queries:

```kotlin
@Service
class AsyncReportService(
    private val crossTenantQueryService: CrossTenantQueryService,
    private val reportRepository: ReportRepository,
    private val notificationService: NotificationService
) {
    
    @Async
    fun generateTenantComparisonReport(requestId: UUID, userId: UUID) {
        try {
            // Mark report as processing
            reportRepository.updateStatus(requestId, ReportStatus.PROCESSING)
            
            // Generate report (may take minutes)
            val data = crossTenantQueryService.getTenantStatistics()
            val report = generateComparisonReport(data)
            
            // Save report
            reportRepository.saveReport(requestId, report)
            reportRepository.updateStatus(requestId, ReportStatus.COMPLETED)
            
            // Notify user
            notificationService.notifyReportReady(userId, requestId)
            
        } catch (e: Exception) {
            reportRepository.updateStatus(requestId, ReportStatus.FAILED)
            logger.error("Failed to generate report {}", requestId, e)
        }
    }
}
```

## Performance Optimization

### 1. Parallel Query Execution

Query multiple tenants in parallel:

```kotlin
@Service
class ParallelCrossTenantQueryService(
    private val jdbcTemplate: JdbcTemplate,
    private val tenantRepository: TenantRepository,
    private val executor: ExecutorService
) {
    
    fun getTenantStatisticsParallel(): List<TenantStats> {
        val tenants = tenantRepository.findAllActive()
        
        // Query each tenant in parallel
        val futures = tenants.map { tenant ->
            CompletableFuture.supplyAsync({
                queryTenantStats(tenant.id)
            }, executor)
        }
        
        // Wait for all to complete
        return CompletableFuture.allOf(*futures.toTypedArray())
            .thenApply { futures.map { it.join() } }
            .get(30, TimeUnit.SECONDS)
    }
    
    private fun queryTenantStats(tenantId: UUID): TenantStats {
        val schemaName = "tenant_${tenantId.toString().replace("-", "_")}"
        
        return jdbcTemplate.queryForObject("""
            SELECT 
                COUNT(*) as user_count,
                SUM(storage_used_bytes) as storage_used
            FROM $schemaName.users
        """) { rs, _ ->
            TenantStats(
                tenantId = tenantId,
                userCount = rs.getInt("user_count"),
                storageUsed = rs.getLong("storage_used")
            )
        }!!
    }
}
```

### 2. Caching

Cache aggregated results:

```kotlin
@Service
class CachedReportingService(
    private val crossTenantQueryService: CrossTenantQueryService,
    private val cacheManager: CacheManager
) {
    
    @Cacheable("platform-stats", key = "'daily-' + #date")
    fun getPlatformStatsForDate(date: LocalDate): PlatformStats {
        return crossTenantQueryService.calculatePlatformStats(date)
    }
    
    @CacheEvict("platform-stats", allEntries = true)
    @Scheduled(cron = "0 0 2 * * *") // Clear cache daily at 2 AM
    fun clearCache() {
        logger.info("Cleared platform stats cache")
    }
}
```

### 3. Sampling

For very large datasets, use sampling:

```kotlin
fun getApproximateTenantStats(): List<TenantStats> {
    val tenants = tenantRepository.findAllActive()
    
    // Sample 10% of tenants
    val sample = tenants.shuffled().take((tenants.size * 0.1).toInt())
    
    val sampleStats = sample.map { queryTenantStats(it.id) }
    
    // Extrapolate to full population
    return extrapolateStats(sampleStats, tenants.size, sample.size)
}
```

## Security Considerations

### 1. Access Control

Restrict cross-tenant queries to admin users:

```kotlin
@PreAuthorize("hasRole('PLATFORM_ADMIN')")
@GetMapping("/admin/cross-tenant-report")
fun getCrossTenantReport(): Report {
    return crossTenantQueryService.generateReport()
}
```

### 2. Data Anonymization

Anonymize sensitive data in cross-tenant reports:

```kotlin
fun getAnonymizedTenantComparison(): List<AnonymizedTenantStats> {
    return crossTenantQueryService.getTenantStatistics()
        .map { stats ->
            AnonymizedTenantStats(
                tenantId = hashTenantId(stats.tenantId), // Hash instead of real ID
                userCount = stats.userCount,
                storageUsed = stats.storageUsed
                // Exclude PII
            )
        }
}
```

### 3. Audit Logging

Log all cross-tenant queries:

```kotlin
@Aspect
@Component
class CrossTenantQueryAuditAspect {
    
    @Around("@annotation(CrossTenantQuery)")
    fun auditCrossTenantQuery(joinPoint: ProceedingJoinPoint): Any? {
        val user = SecurityContextHolder.getContext().authentication.name
        val method = joinPoint.signature.name
        
        auditLogger.info(
            "Cross-tenant query executed: user={}, method={}",
            user,
            method
        )
        
        return joinPoint.proceed()
    }
}
```

## Best Practices

1. **Use Pre-Aggregation**: For large tenant counts, pre-aggregate data instead of real-time queries
2. **Implement Caching**: Cache cross-tenant query results with appropriate TTL
3. **Query in Parallel**: Use parallel execution for schema-per-tenant queries
4. **Limit Result Sets**: Implement pagination and limits on cross-tenant queries
5. **Monitor Performance**: Track query execution time and optimize slow queries
6. **Separate Analytics DB**: Consider a dedicated analytics database for reporting
7. **Use Materialized Views**: Refresh materialized views periodically for common reports
8. **Implement Rate Limiting**: Prevent abuse of expensive cross-tenant queries

## References

- [PostgreSQL Materialized Views](https://www.postgresql.org/docs/16/rules-materializedviews.html)
- [PostgreSQL Foreign Data Wrappers](https://www.postgresql.org/docs/16/postgres-fdw.html)
- [Spring Boot Async Processing](https://spring.io/guides/gs/async-method/)
