# Prometheus Metrics Guide

## Overview

This guide covers Prometheus metric types, custom metrics in Spring Boot, naming conventions, and alerting rules based on 2024 best practices.

## Metric Types

### 1. Counter

Monotonically increasing value (only goes up or resets to zero).

**Use Cases**:

- Request counts
- Error counts
- Task completions
- Events processed

**Spring Boot Example**:

```kotlin
import io.micrometer.core.instrument.MeterRegistry
import org.springframework.stereotype.Service

@Service
class OrderService(
    private val meterRegistry: MeterRegistry
) {
    private val ordersCreated = meterRegistry.counter(
        "orders_created_total",
        "type", "online",
        "status", "success"
    )
    
    fun createOrder(order: Order) {
        // Process order
        processOrder(order)
        
        // Increment counter
        ordersCreated.increment()
    }
}
```

**PromQL Queries**:

```promql
# Rate of orders created per second (5m window)
rate(orders_created_total[5m])

# Total orders created in last hour
increase(orders_created_total[1h])

# Orders by type
sum by (type) (rate(orders_created_total[5m]))
```

### 2. Gauge

Current value that can go up or down.

**Use Cases**:

- Current memory usage
- Queue size
- Active connections
- Temperature readings

**Spring Boot Example**:

```kotlin
@Service
class QueueMonitor(
    private val meterRegistry: MeterRegistry,
    private val orderQueue: OrderQueue
) {
    init {
        // Register gauge
        meterRegistry.gauge(
            "order_queue_size",
            Tags.of("queue", "orders"),
            orderQueue
        ) { it.size().toDouble() }
    }
    
    // Alternative: Manual gauge update
    private val activeConnections = meterRegistry.gauge(
        "active_connections",
        AtomicInteger(0)
    )!!
    
    fun onConnectionOpened() {
        activeConnections.incrementAndGet()
    }
    
    fun onConnectionClosed() {
        activeConnections.decrementAndGet()
    }
}
```

**PromQL Queries**:

```promql
# Current queue size
order_queue_size

# Average queue size over 5 minutes
avg_over_time(order_queue_size[5m])

# Maximum queue size in last hour
max_over_time(order_queue_size[1h])
```

### 3. Histogram

Samples observations and counts them in configurable buckets.

**Use Cases**:

- Request durations
- Response sizes
- Query execution times

**Spring Boot Example**:

```kotlin
import io.micrometer.core.instrument.Timer
import org.springframework.stereotype.Service

@Service
class PaymentService(
    private val meterRegistry: MeterRegistry
) {
    private val paymentDuration = Timer.builder("payment_processing_duration_seconds")
        .description("Time to process payment")
        .tags("service", "payment")
        .publishPercentiles(0.5, 0.95, 0.99) // p50, p95, p99
        .publishPercentileHistogram()
        .serviceLevelObjectives(
            Duration.ofMillis(100),
            Duration.ofMillis(500),
            Duration.ofSeconds(1),
            Duration.ofSeconds(5)
        )
        .register(meterRegistry)
    
    fun processPayment(payment: Payment): PaymentResult {
        return paymentDuration.recordCallable {
            // Process payment
            executePayment(payment)
        }!!
    }
}
```

**PromQL Queries**:

```promql
# p95 latency
histogram_quantile(0.95, rate(payment_processing_duration_seconds_bucket[5m]))

# p99 latency
histogram_quantile(0.99, rate(payment_processing_duration_seconds_bucket[5m]))

# Average duration
rate(payment_processing_duration_seconds_sum[5m]) / 
rate(payment_processing_duration_seconds_count[5m])

# Requests slower than 1s
sum(rate(payment_processing_duration_seconds_bucket{le="1.0"}[5m]))
```

### 4. Summary

Similar to histogram but calculates quantiles on client side.

**Note**: Histograms are generally preferred over summaries in modern Prometheus setups (2024 best practice).

## Metric Naming Conventions

### Standard Format

```
<namespace>_<subsystem>_<name>_<unit>
```

**Examples**:

```
http_requests_total
http_request_duration_seconds
database_queries_total
database_query_duration_seconds
cache_hits_total
cache_misses_total
memory_usage_bytes
cpu_usage_ratio
```

### Rules

1. **Use base units**:
   - Seconds (not milliseconds)
   - Bytes (not kilobytes)
   - Ratio (0-1, not percentage)

2. **Suffix conventions**:
   - `_total` for counters
   - `_seconds` for durations
   - `_bytes` for sizes
   - `_ratio` for ratios (0-1)
   - `_info` for info metrics (gauge with value 1)

3. **Use snake_case** (not camelCase or kebab-case)

4. **Avoid**:
   - Verbs in metric names
   - Redundant prefixes
   - High-cardinality labels

### Spring Boot Examples

```kotlin
@Service
class MetricsService(
    private val meterRegistry: MeterRegistry
) {
    // ✅ Good naming
    private val requestsTotal = meterRegistry.counter(
        "http_requests_total",
        "method", "GET",
        "endpoint", "/api/users"
    )
    
    private val requestDuration = Timer.builder("http_request_duration_seconds")
        .tags("method", "GET")
        .register(meterRegistry)
    
    private val cacheHits = meterRegistry.counter(
        "cache_hits_total",
        "cache", "user"
    )
    
    // ❌ Bad naming
    private val badCounter = meterRegistry.counter(
        "getUserRequests",  // camelCase, verb, no unit
        "user_email", "user@example.com"  // high cardinality!
    )
}
```

## Custom Metrics in Spring Boot

### Application Metrics

```kotlin
import io.micrometer.core.instrument.MeterRegistry
import io.micrometer.core.instrument.Tags
import org.springframework.stereotype.Component

@Component
class ApplicationMetrics(
    private val meterRegistry: MeterRegistry
) {
    // Business metrics
    fun recordOrderPlaced(order: Order) {
        meterRegistry.counter(
            "orders_placed_total",
            Tags.of(
                "tenant_id", order.tenantId,
                "order_type", order.type.name,
                "payment_method", order.paymentMethod
            )
        ).increment()
        
        meterRegistry.summary(
            "order_amount_dollars",
            Tags.of("tenant_id", order.tenantId)
        ).record(order.amount.toDouble())
    }
    
    // System metrics
    fun recordCacheOperation(hit: Boolean, cacheName: String) {
        val metricName = if (hit) "cache_hits_total" else "cache_misses_total"
        meterRegistry.counter(
            metricName,
            "cache", cacheName
        ).increment()
    }
    
    // Error metrics
    fun recordError(errorType: String, operation: String) {
        meterRegistry.counter(
            "errors_total",
            Tags.of(
                "error_type", errorType,
                "operation", operation
            )
        ).increment()
    }
}
```

### Multi-Tenant Metrics

```kotlin
@Component
class TenantMetrics(
    private val meterRegistry: MeterRegistry
) {
    fun recordTenantRequest(tenantId: String, endpoint: String) {
        meterRegistry.counter(
            "tenant_requests_total",
            Tags.of(
                "tenant_id", tenantId,
                "endpoint", endpoint
            )
        ).increment()
    }
    
    fun recordTenantResourceUsage(tenantId: String, resourceType: String, amount: Double) {
        meterRegistry.gauge(
            "tenant_resource_usage",
            Tags.of(
                "tenant_id", tenantId,
                "resource_type", resourceType
            ),
            amount
        )
    }
}
```

### Aspect-Based Metrics

```kotlin
import org.aspectj.lang.ProceedingJoinPoint
import org.aspectj.lang.annotation.Around
import org.aspectj.lang.annotation.Aspect
import org.springframework.stereotype.Component

@Aspect
@Component
class MetricsAspect(
    private val meterRegistry: MeterRegistry
) {
    @Around("@annotation(timed)")
    fun measureExecutionTime(
        joinPoint: ProceedingJoinPoint,
        timed: Timed
    ): Any? {
        val timer = Timer.builder(timed.value)
            .tags("class", joinPoint.signature.declaringTypeName)
            .tags("method", joinPoint.signature.name)
            .register(meterRegistry)
        
        return timer.recordCallable {
            joinPoint.proceed()
        }
    }
}

@Target(AnnotationTarget.FUNCTION)
@Retention(AnnotationRetention.RUNTIME)
annotation class Timed(val value: String)

// Usage
@Service
class UserService {
    @Timed("user_fetch_duration_seconds")
    fun fetchUser(userId: String): User {
        // Fetch user
    }
}
```

## Recording Rules

Recording rules precompute expensive queries for faster dashboard loading.

### Basic Recording Rules

```yaml
# prometheus-rules.yml
groups:
  - name: api_metrics
    interval: 30s
    rules:
      # Request rate per endpoint
      - record: job:http_requests:rate5m
        expr: sum by (job, endpoint) (rate(http_requests_total[5m]))
      
      # Error rate
      - record: job:http_errors:rate5m
        expr: sum by (job) (rate(http_requests_total{status=~"5.."}[5m]))
      
      # p95 latency
      - record: job:http_request_duration:p95
        expr: histogram_quantile(0.95, sum by (job, le) (rate(http_request_duration_seconds_bucket[5m])))
      
      # p99 latency
      - record: job:http_request_duration:p99
        expr: histogram_quantile(0.99, sum by (job, le) (rate(http_request_duration_seconds_bucket[5m])))

  - name: tenant_metrics
    interval: 1m
    rules:
      # Requests per tenant
      - record: tenant:requests:rate5m
        expr: sum by (tenant_id) (rate(tenant_requests_total[5m]))
      
      # Resource usage per tenant
      - record: tenant:resource_usage:sum
        expr: sum by (tenant_id, resource_type) (tenant_resource_usage)
```

### Naming Convention for Recording Rules

Format: `level:metric:operations`

**Examples**:

```
job:http_requests:rate5m
instance:cpu_usage:avg
tenant:requests:rate1m
cluster:memory_usage:sum
```

## Alerting Rules

### Critical Alerts

```yaml
# prometheus-alerts.yml
groups:
  - name: critical_alerts
    rules:
      # High error rate
      - alert: HighErrorRate
        expr: |
          sum by (job) (rate(http_requests_total{status=~"5.."}[5m])) /
          sum by (job) (rate(http_requests_total[5m])) > 0.05
        for: 5m
        labels:
          severity: critical
          team: backend
        annotations:
          summary: "High error rate detected"
          description: "{{ $labels.job }} has error rate of {{ $value | humanizePercentage }}"
      
      # High latency
      - alert: HighLatency
        expr: |
          histogram_quantile(0.95,
            sum by (job, le) (rate(http_request_duration_seconds_bucket[5m]))
          ) > 1.0
        for: 10m
        labels:
          severity: warning
          team: backend
        annotations:
          summary: "High latency detected"
          description: "{{ $labels.job }} p95 latency is {{ $value }}s"
      
      # Service down
      - alert: ServiceDown
        expr: up{job="api-service"} == 0
        for: 1m
        labels:
          severity: critical
          team: sre
        annotations:
          summary: "Service is down"
          description: "{{ $labels.instance }} has been down for more than 1 minute"
      
      # High memory usage
      - alert: HighMemoryUsage
        expr: |
          (process_resident_memory_bytes / node_memory_MemTotal_bytes) > 0.9
        for: 5m
        labels:
          severity: warning
          team: sre
        annotations:
          summary: "High memory usage"
          description: "{{ $labels.instance }} memory usage is {{ $value | humanizePercentage }}"
```

### Tenant-Specific Alerts

```yaml
groups:
  - name: tenant_alerts
    rules:
      # Tenant quota exceeded
      - alert: TenantQuotaExceeded
        expr: tenant:requests:rate5m > on(tenant_id) tenant_quota_requests_per_second
        for: 5m
        labels:
          severity: warning
          team: platform
        annotations:
          summary: "Tenant quota exceeded"
          description: "Tenant {{ $labels.tenant_id }} exceeded request quota"
      
      # Tenant high error rate
      - alert: TenantHighErrorRate
        expr: |
          sum by (tenant_id) (rate(tenant_requests_total{status=~"5.."}[5m])) /
          sum by (tenant_id) (rate(tenant_requests_total[5m])) > 0.1
        for: 10m
        labels:
          severity: warning
          team: support
        annotations:
          summary: "High error rate for tenant"
          description: "Tenant {{ $labels.tenant_id }} has {{ $value | humanizePercentage }} error rate"
```

### SLO-Based Alerts

```yaml
groups:
  - name: slo_alerts
    rules:
      # Error budget burn rate
      - alert: ErrorBudgetBurnRateHigh
        expr: |
          (
            sum(rate(http_requests_total{status=~"5.."}[1h])) /
            sum(rate(http_requests_total[1h]))
          ) > (1 - 0.999) * 14.4  # 99.9% SLO, 14.4x burn rate
        for: 5m
        labels:
          severity: critical
          team: sre
        annotations:
          summary: "Error budget burning too fast"
          description: "Error budget will be exhausted in {{ $value | humanizeDuration }}"
      
      # Latency SLO violation
      - alert: LatencySLOViolation
        expr: |
          histogram_quantile(0.99,
            sum by (le) (rate(http_request_duration_seconds_bucket[5m]))
          ) > 0.5
        for: 15m
        labels:
          severity: warning
          team: backend
        annotations:
          summary: "Latency SLO violated"
          description: "p99 latency {{ $value }}s exceeds 500ms SLO"
```

## Best Practices

### 1. Avoid High Cardinality

```kotlin
// ❌ Bad: High cardinality (unique per user)
meterRegistry.counter(
    "requests_total",
    "user_id", userId,  // Millions of unique values!
    "user_email", email
)

// ✅ Good: Low cardinality
meterRegistry.counter(
    "requests_total",
    "user_tier", userTier,  // Limited values: free, premium, enterprise
    "endpoint", endpoint
)
```

### 2. Use Consistent Labels

```kotlin
// Use same label names across metrics
meterRegistry.counter("http_requests_total", "method", "GET", "endpoint", "/api/users")
meterRegistry.counter("http_errors_total", "method", "GET", "endpoint", "/api/users")
meterRegistry.timer("http_duration_seconds", "method", "GET", "endpoint", "/api/users")
```

### 3. Instrument at Boundaries

- HTTP endpoints (requests, responses, errors)
- Database calls (queries, connections, errors)
- External API calls (requests, latency, errors)
- Message queue operations (published, consumed, errors)

### 4. Use Recording Rules for Expensive Queries

Precompute complex aggregations:

```yaml
- record: job:http_request_duration:p99
  expr: histogram_quantile(0.99, sum by (job, le) (rate(http_request_duration_seconds_bucket[5m])))
```

### 5. Set Appropriate Alert Thresholds

- Use `for` clause to avoid flapping
- Set severity levels (critical, warning, info)
- Include runbook links in annotations

## References

- [Prometheus Metric Types](https://prometheus.io/docs/concepts/metric_types/)
- [Prometheus Naming Best Practices](https://prometheus.io/docs/practices/naming/)
- [Prometheus Recording Rules](https://prometheus.io/docs/prometheus/latest/configuration/recording_rules/)
- [Prometheus Alerting Rules](https://prometheus.io/docs/prometheus/latest/configuration/alerting_rules/)
- [Micrometer Documentation](https://micrometer.io/docs)
