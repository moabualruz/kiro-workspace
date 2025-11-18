# Tenant Management Module

This module provides comprehensive tenant feature flags, usage metering, quota enforcement, cost allocation, and anomaly detection capabilities for multi-tenant SaaS applications.

## Features

### 1. Feature Flags

Tenant-aware feature flags with multiple scopes and gradual rollout support.

**Scopes:**

- **GLOBAL**: Enabled for all tenants
- **TENANT**: Specific to a single tenant
- **PLAN**: All tenants on a specific plan (free, pro, enterprise)
- **ENVIRONMENT**: Environment-specific (dev, staging, production)

**Capabilities:**

- Multi-level caching (Caffeine L1 + Redis L2)
- Rollout percentage for gradual feature releases
- User-specific rollout (consistent per user)
- Scope priority: TENANT > PLAN > ENVIRONMENT > GLOBAL

**Example Usage:**

```kotlin
@Service
class MyService(private val featureFlagService: FeatureFlagService) {
    
    fun processData() {
        val tenantId = TenantContext.getCurrentTenantId()
        
        // Check if feature is enabled
        if (featureFlagService.isEnabled("feature.advanced-analytics", tenantId)) {
            // Run advanced analytics
            performAdvancedAnalytics()
        }
    }
}
```

### 2. Usage Metering

Track tenant resource consumption for billing and analytics.

**Metrics Tracked:**

- API calls (REST/GraphQL)
- Storage usage (database and object storage)
- Kafka messages (event publishing)
- Compute time (workflow execution)
- Network data transfer

**Real-time Tracking:**

- Prometheus metrics for monitoring
- Redis for hourly aggregation
- Database for historical tracking

**Example Usage:**

```kotlin
@Service
class ApiService(private val usageMeteringService: UsageMeteringService) {
    
    @PostMapping("/api/data")
    fun createData(@RequestBody data: Data): ResponseEntity<Data> {
        val tenantId = TenantContext.getCurrentTenantId()
        
        // Record API call
        usageMeteringService.recordApiCall(tenantId, "/api/data")
        
        // Process request
        val result = processData(data)
        
        // Record storage usage
        usageMeteringService.recordStorageUsage(tenantId, result.sizeInBytes)
        
        return ResponseEntity.ok(result)
    }
}
```

### 3. Quota Enforcement

Prevent tenants from exceeding plan limits using token bucket algorithm.

**Quota Types:**

- API calls per hour
- Storage (GB)
- Maximum users
- Maximum workflows
- Kafka messages per day

**Enforcement Methods:**

- Automatic via `@CheckQuota` annotation
- Manual via `quotaEnforcementService.enforceQuota()`
- Rate limiting via `@RateLimit` annotation

**Example Usage:**

```kotlin
@RestController
class DataController(private val dataService: DataService) {
    
    @CheckQuota(type = QuotaType.API_CALLS_PER_HOUR)
    @PostMapping("/api/data")
    fun createData(@RequestBody data: Data): ResponseEntity<Data> {
        return ResponseEntity.ok(dataService.create(data))
    }
}
```

### 4. Cost Allocation

Calculate infrastructure costs attributed to each tenant.

**Cost Categories:**

- Database (storage and IOPS)
- Messaging (Kafka throughput)
- Storage (MinIO usage)
- Compute (CPU and memory hours)
- Network (egress bytes)

**Features:**

- Monthly cost calculation
- Cost trend analysis (12-month history)
- Dynamic cost rate updates
- Detailed cost breakdown

**Example Usage:**

```kotlin
@Service
class BillingService(private val costAllocationService: CostAllocationService) {
    
    fun generateInvoice(tenantId: UUID, period: YearMonth) {
        val allocation = costAllocationService.calculateMonthlyCost(tenantId, period)
        
        println("Total cost: ${allocation.totalCost}")
        allocation.costs.forEach { (category, cost) ->
            println("$category: $cost")
        }
    }
}
```

### 5. Anomaly Detection

Automatically detect unusual usage patterns.

**Detects:**

- API call spikes (10x normal)
- Unusual storage growth (100GB+ in 1 hour)
- High error rates (>50%)
- Off-hours activity
- Geographic anomalies

**Features:**

- Scheduled detection (every 5 minutes)
- Severity levels (LOW, MEDIUM, HIGH, CRITICAL)
- Alert integration
- Anomaly acknowledgment

**Example Usage:**

```kotlin
@Service
class MonitoringService(private val anomalyDetectionService: AnomalyDetectionService) {
    
    fun checkTenantHealth(tenantId: UUID) {
        val anomalies = anomalyDetectionService.getRecentAnomalies(tenantId, hoursBack = 24)
        
        anomalies.forEach { anomaly ->
            println("${anomaly.severity}: ${anomaly.message}")
            
            if (anomaly.severity == AnomalySeverity.CRITICAL) {
                // Take action
                notifyOps(anomaly)
            }
        }
    }
}
```

## REST API

### Feature Flags

```bash
# Check if feature is enabled
GET /api/v1/tenant-management/features/{flagKey}/enabled

# Get all enabled features
GET /api/v1/tenant-management/features

# Create/update feature flag (admin)
POST /api/v1/tenant-management/features
{
  "key": "feature.advanced-analytics",
  "enabled": true,
  "scope": "PLAN",
  "plan": "PRO",
  "rolloutPercentage": 50
}
```

### Usage Metering

```bash
# Get current hourly usage
GET /api/v1/tenant-management/usage/current

# Get aggregated usage for a period
GET /api/v1/tenant-management/usage/2024/11
```

### Quotas

```bash
# Get all quotas
GET /api/v1/tenant-management/quotas

# Get specific quota
GET /api/v1/tenant-management/quotas/API_CALLS_PER_HOUR
```

### Costs

```bash
# Get monthly cost
GET /api/v1/tenant-management/costs/2024/11

# Get cost trend (12 months)
GET /api/v1/tenant-management/costs/trend
```

### Anomalies

```bash
# Get recent anomalies
GET /api/v1/tenant-management/anomalies?hoursBack=24

# Get anomaly statistics
GET /api/v1/tenant-management/anomalies/stats?daysBack=30
```

## Configuration

### Application Properties

```yaml
# Feature flags
feature-flags:
  cache-ttl-minutes: 5
  redis-enabled: true

# Usage metering
usage-metering:
  async-enabled: true
  batch-size: 100

# Quotas
quotas:
  rate-limit-requests-per-minute: 1000
  storage-limit-gb: 1000

# Cost allocation
cost-allocation:
  database-rate-per-gb: 0.10
  messaging-rate-per-message: 0.000001
  storage-rate-per-gb: 0.023
  compute-rate-per-hour: 0.0416
  network-rate-per-gb: 0.09

# Anomaly detection
anomaly-detection:
  enabled: true
  check-interval-minutes: 5
  api-spike-threshold: 10
  storage-growth-threshold-gb: 100
```

## Database Schema

### Feature Flags Table

```sql
CREATE TABLE feature_flags (
    id UUID PRIMARY KEY,
    key VARCHAR(255) NOT NULL,
    enabled BOOLEAN NOT NULL,
    scope VARCHAR(50) NOT NULL,
    tenant_id UUID,
    plan VARCHAR(50),
    environment VARCHAR(50),
    rollout_percentage INT DEFAULT 100,
    metadata JSONB,
    created_at BIGINT NOT NULL,
    updated_at BIGINT NOT NULL,
    UNIQUE(key, scope, tenant_id, plan, environment)
);
```

### Usage Metrics Table

```sql
CREATE TABLE usage_metrics (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    metric_type VARCHAR(50) NOT NULL,
    quantity BIGINT NOT NULL,
    timestamp BIGINT NOT NULL,
    metadata JSONB,
    FOREIGN KEY (tenant_id) REFERENCES tenants(id)
);

CREATE INDEX idx_usage_metrics_tenant_timestamp 
    ON usage_metrics(tenant_id, timestamp DESC);
```

### Tenant Quotas Table

```sql
CREATE TABLE tenant_quotas (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL UNIQUE,
    plan VARCHAR(50) NOT NULL,
    limits JSONB NOT NULL,
    created_at BIGINT NOT NULL,
    updated_at BIGINT NOT NULL,
    FOREIGN KEY (tenant_id) REFERENCES tenants(id)
);
```

### Cost Allocations Table

```sql
CREATE TABLE cost_allocations (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    period VARCHAR(7) NOT NULL,
    costs JSONB NOT NULL,
    total_cost DECIMAL(19, 4) NOT NULL,
    created_at BIGINT NOT NULL,
    FOREIGN KEY (tenant_id) REFERENCES tenants(id),
    UNIQUE(tenant_id, period)
);
```

### Anomalies Table

```sql
CREATE TABLE usage_anomalies (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    anomaly_type VARCHAR(100) NOT NULL,
    severity VARCHAR(50) NOT NULL,
    message TEXT NOT NULL,
    current_value BIGINT NOT NULL,
    expected_value BIGINT NOT NULL,
    metadata JSONB,
    detected_at BIGINT NOT NULL,
    acknowledged BOOLEAN DEFAULT FALSE,
    acknowledged_at BIGINT,
    FOREIGN KEY (tenant_id) REFERENCES tenants(id)
);

CREATE INDEX idx_anomalies_tenant_detected 
    ON usage_anomalies(tenant_id, detected_at DESC);
```

## Caching Strategy

### L1 Cache (Caffeine)

- **TTL**: 5 minutes
- **Size**: 1000 entries
- **Use**: Feature flags, quota limits
- **Scope**: Single instance

### L2 Cache (Redis)

- **TTL**: 1 hour
- **Use**: Feature flags, usage aggregation
- **Scope**: Distributed across instances

### L3 (Database)

- **Use**: Source of truth
- **Scope**: Persistent storage

## Monitoring

### Prometheus Metrics

```promql
# Feature flag checks
rate(feature_flag_checks_total[5m])

# Usage metrics
rate(usage_metric_total[5m])

# Quota enforcement
rate(quota_exceeded_total[5m])

# Anomalies detected
rate(anomalies_detected_total[5m])
```

### Grafana Dashboards

Create dashboards for:

- Feature flag adoption
- Tenant usage trends
- Quota utilization
- Cost breakdown
- Anomaly detection

## Best Practices

### Feature Flags

1. **Use meaningful names**: `feature.advanced-analytics`, not `flag1`
2. **Document purpose**: Add metadata explaining the feature
3. **Set rollout percentage**: Start at 0%, gradually increase to 100%
4. **Monitor adoption**: Track which tenants use the feature
5. **Clean up**: Remove flags after full rollout or deprecation

### Usage Metering

1. **Record at the right level**: Record at API entry point, not in every function
2. **Use async recording**: Don't block requests for metric recording
3. **Batch aggregation**: Aggregate metrics periodically, not per request
4. **Set retention**: Archive old metrics to save storage

### Quota Enforcement

1. **Set realistic limits**: Based on plan and infrastructure capacity
2. **Provide warnings**: Alert tenants at 80% quota usage
3. **Allow overages**: Consider allowing temporary overages with additional charges
4. **Review regularly**: Adjust limits based on actual usage patterns

### Cost Allocation

1. **Update rates regularly**: Reflect actual infrastructure costs
2. **Communicate clearly**: Show cost breakdown to tenants
3. **Offer discounts**: Volume discounts for high-usage tenants
4. **Forecast costs**: Help tenants predict monthly bills

### Anomaly Detection

1. **Tune thresholds**: Adjust based on your workload patterns
2. **Investigate anomalies**: Don't ignore alerts
3. **Implement auto-remediation**: Automatically scale or throttle if needed
4. **Learn from patterns**: Use anomalies to improve capacity planning

## Testing

### Unit Tests

```kotlin
@Test
fun testFeatureFlagEnabledForTenant() {
    val tenantId = UUID.randomUUID()
    val flag = FeatureFlag(
        key = "test.feature",
        enabled = true,
        scope = FeatureFlagScope.TENANT,
        tenantId = tenantId
    )
    
    featureFlagRepository.save(flag)
    
    assertTrue(featureFlagService.isEnabled("test.feature", tenantId))
}
```

### Integration Tests

```kotlin
@SpringBootTest
class TenantManagementIntegrationTest {
    
    @Test
    fun testQuotaEnforcement() {
        val tenantId = UUID.randomUUID()
        
        // Record usage up to limit
        repeat(1000) {
            usageMeteringService.recordApiCall(tenantId, "/api/data")
        }
        
        // Next call should fail
        assertThrows<QuotaExceededException> {
            quotaEnforcementService.enforceQuota(tenantId, QuotaType.API_CALLS_PER_HOUR)
        }
    }
}
```

## Troubleshooting

### Feature Flag Not Working

1. Check cache: Verify flag is in Redis/Caffeine
2. Check scope: Ensure scope matches tenant/plan/environment
3. Check rollout: If rollout < 100%, may not be enabled for all users
4. Check database: Verify flag exists in database

### Quota Exceeded Errors

1. Check usage: Review actual usage vs limit
2. Check plan: Verify tenant is on correct plan
3. Check reset: Quotas reset hourly/daily depending on type
4. Check overrides: Verify no manual quota overrides

### Anomalies Not Detected

1. Check scheduling: Verify anomaly detection job is running
2. Check thresholds: Adjust detection thresholds if too strict
3. Check data: Verify usage metrics are being recorded
4. Check alerts: Verify alert service is configured

## Future Enhancements

- [ ] Machine learning-based anomaly detection
- [ ] Predictive quota warnings
- [ ] Custom quota types per tenant
- [ ] Chargeback reports
- [ ] Usage forecasting
- [ ] Automated quota adjustments
- [ ] Multi-currency cost allocation
- [ ] SLA-based billing
