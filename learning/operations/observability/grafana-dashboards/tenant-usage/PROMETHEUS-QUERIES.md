# Prometheus Queries for Tenant Usage Metrics

This document provides comprehensive Prometheus Query Language (PromQL) patterns for multi-tenant usage metrics, cost allocation, and quota tracking.

## Metric Naming Conventions

All tenant metrics follow this naming pattern:

```
tenant_<metric_name>{tenant_id="<tenant_id>", ...}
```

### Core Metrics

- `tenant_api_requests_total` - Counter for total API requests per tenant
- `tenant_api_latency_seconds` - Histogram for API request latency
- `tenant_storage_bytes` - Gauge for current storage usage
- `tenant_active_users` - Gauge for active users
- `tenant_cost_total` - Counter for cumulative costs
- `tenant_cost_by_category` - Counter for costs by category (compute, storage, network, database)
- `tenant_quota_api_requests` - Gauge for API request quota limit
- `tenant_quota_storage_bytes` - Gauge for storage quota limit
- `tenant_quota_users` - Gauge for user quota limit
- `tenant_quota_monthly_cost` - Gauge for monthly cost quota
- `tenant_anomaly_score` - Gauge for anomaly detection score (0-100)

## Usage Metrics Queries

### API Request Rate

**5-minute request rate per tenant:**
```promql
sum(rate(tenant_api_requests_total{tenant_id=~"$tenant_id"}[5m])) by (tenant_id)
```

**Hourly request volume:**
```promql
sum(increase(tenant_api_requests_total{tenant_id=~"$tenant_id"}[1h])) by (tenant_id)
```

**Daily request volume:**
```promql
sum(increase(tenant_api_requests_total{tenant_id=~"$tenant_id"}[1d])) by (tenant_id)
```

**Top 10 tenants by request rate:**
```promql
topk(10, sum(rate(tenant_api_requests_total[5m])) by (tenant_id))
```

### Storage Usage

**Current storage per tenant:**
```promql
sum(tenant_storage_bytes{tenant_id=~"$tenant_id"}) by (tenant_id)
```

**Storage growth rate (bytes per hour):**
```promql
sum(rate(tenant_storage_bytes{tenant_id=~"$tenant_id"}[1h])) by (tenant_id)
```

**Storage as percentage of quota:**
```promql
(sum(tenant_storage_bytes{tenant_id=~"$tenant_id"}) by (tenant_id) / 
 on(tenant_id) group_left() 
 sum(tenant_quota_storage_bytes{tenant_id=~"$tenant_id"}) by (tenant_id)) * 100
```

### Active Users

**Current active users per tenant:**
```promql
sum(tenant_active_users{tenant_id=~"$tenant_id"}) by (tenant_id)
```

**User quota utilization:**
```promql
(sum(tenant_active_users{tenant_id=~"$tenant_id"}) by (tenant_id) / 
 on(tenant_id) group_left() 
 sum(tenant_quota_users{tenant_id=~"$tenant_id"}) by (tenant_id)) * 100
```

### API Latency

**95th percentile latency (p95):**
```promql
histogram_quantile(0.95, 
  sum(rate(tenant_api_latency_seconds_bucket{tenant_id=~"$tenant_id"}[5m])) by (le, tenant_id)
) * 1000
```

**99th percentile latency (p99):**
```promql
histogram_quantile(0.99, 
  sum(rate(tenant_api_latency_seconds_bucket{tenant_id=~"$tenant_id"}[5m])) by (le, tenant_id)
) * 1000
```

**Average latency:**
```promql
sum(rate(tenant_api_latency_seconds_sum{tenant_id=~"$tenant_id"}[5m])) by (tenant_id) / 
sum(rate(tenant_api_latency_seconds_count{tenant_id=~"$tenant_id"}[5m])) by (tenant_id) * 1000
```

## Cost Allocation Queries

### Total Cost

**Total cost per tenant (cumulative):**
```promql
sum(tenant_cost_total{tenant_id=~"$tenant_id"}) by (tenant_id)
```

**Hourly cost rate:**
```promql
sum(rate(tenant_cost_total{tenant_id=~"$tenant_id"}[1h])) by (tenant_id) * 3600
```

**Daily cost:**
```promql
sum(increase(tenant_cost_total{tenant_id=~"$tenant_id"}[1d])) by (tenant_id)
```

**Monthly cost projection (based on current rate):**
```promql
sum(rate(tenant_cost_total{tenant_id=~"$tenant_id"}[1h])) by (tenant_id) * 3600 * 24 * 30
```

### Cost by Category

**Compute cost per tenant:**
```promql
sum(tenant_cost_by_category{tenant_id=~"$tenant_id", category="compute"}) by (tenant_id)
```

**Storage cost per tenant:**
```promql
sum(tenant_cost_by_category{tenant_id=~"$tenant_id", category="storage"}) by (tenant_id)
```

**Network cost per tenant:**
```promql
sum(tenant_cost_by_category{tenant_id=~"$tenant_id", category="network"}) by (tenant_id)
```

**Database cost per tenant:**
```promql
sum(tenant_cost_by_category{tenant_id=~"$tenant_id", category="database"}) by (tenant_id)
```

**Cost breakdown by category (stacked):**
```promql
sum(rate(tenant_cost_by_category{tenant_id=~"$tenant_id"}[1h])) by (tenant_id, category) * 3600
```

**Top cost categories across all tenants:**
```promql
topk(5, sum(rate(tenant_cost_by_category[1h])) by (category) * 3600)
```

### Cost Trends

**Daily cost trend (7-day window):**
```promql
sum(increase(tenant_cost_total{tenant_id=~"$tenant_id"}[1d])) by (tenant_id)
```

**Weekly cost trend:**
```promql
sum(increase(tenant_cost_total{tenant_id=~"$tenant_id"}[7d])) by (tenant_id)
```

**Cost growth rate (week-over-week):**
```promql
(sum(increase(tenant_cost_total{tenant_id=~"$tenant_id"}[7d])) by (tenant_id) - 
 sum(increase(tenant_cost_total{tenant_id=~"$tenant_id"}[7d] offset 7d)) by (tenant_id)) / 
sum(increase(tenant_cost_total{tenant_id=~"$tenant_id"}[7d] offset 7d)) by (tenant_id) * 100
```

## Quota Tracking Queries

### Quota Utilization

**API request quota usage:**
```promql
(sum(tenant_api_requests_total{tenant_id=~"$tenant_id"}) by (tenant_id) / 
 on(tenant_id) group_left() 
 sum(tenant_quota_api_requests{tenant_id=~"$tenant_id"}) by (tenant_id)) * 100
```

**Storage quota usage:**
```promql
(sum(tenant_storage_bytes{tenant_id=~"$tenant_id"}) by (tenant_id) / 
 on(tenant_id) group_left() 
 sum(tenant_quota_storage_bytes{tenant_id=~"$tenant_id"}) by (tenant_id)) * 100
```

**User quota usage:**
```promql
(sum(tenant_active_users{tenant_id=~"$tenant_id"}) by (tenant_id) / 
 on(tenant_id) group_left() 
 sum(tenant_quota_users{tenant_id=~"$tenant_id"}) by (tenant_id)) * 100
```

**Cost quota usage:**
```promql
(sum(rate(tenant_cost_total{tenant_id=~"$tenant_id"}[1h])) by (tenant_id) / 
 on(tenant_id) group_left() 
 sum(tenant_quota_monthly_cost{tenant_id=~"$tenant_id"}) by (tenant_id)) * 100
```

### Quota Violations

**Tenants exceeding API request quota:**
```promql
sum(tenant_api_requests_total{tenant_id=~"$tenant_id"}) by (tenant_id) > 
on(tenant_id) group_left() 
sum(tenant_quota_api_requests{tenant_id=~"$tenant_id"}) by (tenant_id)
```

**Tenants exceeding storage quota:**
```promql
sum(tenant_storage_bytes{tenant_id=~"$tenant_id"}) by (tenant_id) > 
on(tenant_id) group_left() 
sum(tenant_quota_storage_bytes{tenant_id=~"$tenant_id"}) by (tenant_id)
```

**Tenants exceeding user quota:**
```promql
sum(tenant_active_users{tenant_id=~"$tenant_id"}) by (tenant_id) > 
on(tenant_id) group_left() 
sum(tenant_quota_users{tenant_id=~"$tenant_id"}) by (tenant_id)
```

### Quota Headroom

**Remaining API request quota (percentage):**
```promql
100 - ((sum(tenant_api_requests_total{tenant_id=~"$tenant_id"}) by (tenant_id) / 
 on(tenant_id) group_left() 
 sum(tenant_quota_api_requests{tenant_id=~"$tenant_id"}) by (tenant_id)) * 100)
```

**Remaining storage quota (bytes):**
```promql
(sum(tenant_quota_storage_bytes{tenant_id=~"$tenant_id"}) by (tenant_id) - 
 sum(tenant_storage_bytes{tenant_id=~"$tenant_id"}) by (tenant_id))
```

**Days until storage quota exceeded (based on growth rate):**
```promql
(sum(tenant_quota_storage_bytes{tenant_id=~"$tenant_id"}) by (tenant_id) - 
 sum(tenant_storage_bytes{tenant_id=~"$tenant_id"}) by (tenant_id)) / 
(sum(rate(tenant_storage_bytes{tenant_id=~"$tenant_id"}[1h])) by (tenant_id) * 24)
```

## Anomaly Detection Queries

### Baseline Comparisons

**API request rate vs 7-day average:**
```promql
sum(rate(tenant_api_requests_total{tenant_id=~"$tenant_id"}[5m])) by (tenant_id) / 
avg_over_time((sum(rate(tenant_api_requests_total{tenant_id=~"$tenant_id"}[5m])) by (tenant_id))[7d:5m])
```

**Storage usage vs 7-day average:**
```promql
sum(tenant_storage_bytes{tenant_id=~"$tenant_id"}) by (tenant_id) / 
avg_over_time((sum(tenant_storage_bytes{tenant_id=~"$tenant_id"}) by (tenant_id))[7d:1h])
```

**Cost vs 7-day average:**
```promql
sum(rate(tenant_cost_total{tenant_id=~"$tenant_id"}[1h])) by (tenant_id) / 
avg_over_time((sum(rate(tenant_cost_total{tenant_id=~"$tenant_id"}[1h])) by (tenant_id))[7d:1h])
```

### Anomaly Score

**Anomaly detection score (0-100):**
```promql
sum(tenant_anomaly_score{tenant_id=~"$tenant_id"}) by (tenant_id)
```

**Tenants with high anomaly scores (>70):**
```promql
sum(tenant_anomaly_score{tenant_id=~"$tenant_id"}) by (tenant_id) > 70
```

## Comparative Analysis

### Tenant Ranking

**Top 10 tenants by API requests:**
```promql
topk(10, sum(rate(tenant_api_requests_total[5m])) by (tenant_id))
```

**Top 10 tenants by storage usage:**
```promql
topk(10, sum(tenant_storage_bytes) by (tenant_id))
```

**Top 10 tenants by cost:**
```promql
topk(10, sum(rate(tenant_cost_total[1h])) by (tenant_id) * 3600)
```

### Percentile Analysis

**50th percentile (median) API request rate:**
```promql
quantile(0.5, sum(rate(tenant_api_requests_total[5m])) by (tenant_id))
```

**95th percentile API request rate:**
```promql
quantile(0.95, sum(rate(tenant_api_requests_total[5m])) by (tenant_id))
```

**99th percentile cost per tenant:**
```promql
quantile(0.99, sum(rate(tenant_cost_total[1h])) by (tenant_id) * 3600)
```

## Recording Rules

For frequently used queries, create Prometheus recording rules to improve performance:

```yaml
groups:
  - name: tenant_metrics
    interval: 1m
    rules:
      # API metrics
      - record: tenant:api_requests:rate5m
        expr: sum(rate(tenant_api_requests_total[5m])) by (tenant_id)
      
      - record: tenant:api_latency:p95
        expr: histogram_quantile(0.95, sum(rate(tenant_api_latency_seconds_bucket[5m])) by (le, tenant_id))
      
      # Storage metrics
      - record: tenant:storage:bytes
        expr: sum(tenant_storage_bytes) by (tenant_id)
      
      - record: tenant:storage:quota_usage
        expr: (sum(tenant_storage_bytes) by (tenant_id) / on(tenant_id) group_left() sum(tenant_quota_storage_bytes) by (tenant_id)) * 100
      
      # Cost metrics
      - record: tenant:cost:hourly
        expr: sum(rate(tenant_cost_total[1h])) by (tenant_id) * 3600
      
      - record: tenant:cost:daily
        expr: sum(increase(tenant_cost_total[1d])) by (tenant_id)
      
      # User metrics
      - record: tenant:users:active
        expr: sum(tenant_active_users) by (tenant_id)
      
      - record: tenant:users:quota_usage
        expr: (sum(tenant_active_users) by (tenant_id) / on(tenant_id) group_left() sum(tenant_quota_users) by (tenant_id)) * 100
```

## Best Practices

1. **Use Recording Rules**: Pre-compute expensive queries for dashboards
2. **Label Consistency**: Always include `tenant_id` label for multi-tenant filtering
3. **Time Windows**: Use appropriate time windows (5m for real-time, 1h for trends, 1d for daily)
4. **Aggregation**: Use `sum()` for counters, `avg()` for gauges, `max()` for peaks
5. **Offset Queries**: Use `offset` for period-over-period comparisons
6. **Quantiles**: Use `histogram_quantile()` for latency percentiles
7. **Cardinality**: Monitor label cardinality to prevent performance issues
8. **Alerting**: Create alerts based on quota thresholds and anomaly scores

## References

- [Prometheus Query Language Documentation](https://prometheus.io/docs/prometheus/latest/querying/basics/)
- [PromQL Best Practices](https://prometheus.io/docs/practices/instrumentation/)
- [Histogram Quantiles](https://prometheus.io/docs/practices/histograms/)
