# Tenant-Aware Observability

## Overview

This guide covers implementing tenant-aware observability for multi-tenant SaaS applications, including tenant labels, filtering, per-tenant alerting, and resource tracking.

## Tenant Context Propagation

### Spring Boot Tenant Context

```kotlin
import io.opentelemetry.api.baggage.Baggage
import io.opentelemetry.api.trace.Span
import org.slf4j.MDC

data class TenantContext(
    val tenantId: String,
    val tenantName: String,
    val tier: String,
    val region: String
) {
    companion object {
        private val threadLocal = ThreadLocal<TenantContext>()
        
        fun current(): TenantContext? = threadLocal.get()
        
        fun set(context: TenantContext) {
            threadLocal.set(context)
            
            // Add to MDC for logging
            MDC.put("tenant_id", context.tenantId)
            MDC.put("tenant_tier", context.tier)
            
            // Add to current span
            val span = Span.current()
            span.setAttribute("tenant.id", context.tenantId)
            span.setAttribute("tenant.name", context.tenantName)
            span.setAttribute("tenant.tier", context.tier)
            span.setAttribute("tenant.region", context.region)
            
            // Add to baggage for cross-service propagation
            Baggage.current()
                .toBuilder()
                .put("tenant.id", context.tenantId)
                .put("tenant.tier", context.tier)
                .build()
                .makeCurrent()
        }
        
        fun clear() {
            threadLocal.remove()
            MDC.remove("tenant_id")
            MDC.remove("tenant_tier")
        }
    }
}
```

### Tenant Filter

```kotlin
import org.springframework.stereotype.Component
import org.springframework.web.server.ServerWebExchange
import org.springframework.web.server.WebFilter
import org.springframework.web.server.WebFilterChain
import reactor.core.publisher.Mono

@Component
class TenantContextFilter(
    private val tenantService: TenantService
) : WebFilter {
    
    override fun filter(exchange: ServerWebExchange, chain: WebFilterChain): Mono<Void> {
        val tenantId = extractTenantId(exchange)
            ?: return chain.filter(exchange)
        
        val tenant = tenantService.getTenant(tenantId)
        
        TenantContext.set(TenantContext(
            tenantId = tenant.id,
            tenantName = tenant.name,
            tier = tenant.tier,
            region = tenant.region
        ))
        
        return chain.filter(exchange)
            .doFinally { TenantContext.clear() }
    }
    
    private fun extractTenantId(exchange: ServerWebExchange): String? {
        // From header
        exchange.request.headers.getFirst("X-Tenant-ID")?.let { return it }
        
        // From JWT
        val jwt = extractJwt(exchange)
        jwt?.getClaim("tenant_id")?.asString()?.let { return it }
        
        // From subdomain
        val host = exchange.request.uri.host
        if (host.contains(".")) {
            return host.substringBefore(".")
        }
        
        return null
    }
}
```

## Tenant Metrics

### Custom Tenant Metrics

```kotlin
import io.micrometer.core.instrument.MeterRegistry
import io.micrometer.core.instrument.Tags
import org.springframework.stereotype.Component

@Component
class TenantMetrics(
    private val meterRegistry: MeterRegistry
) {
    
    fun recordRequest(endpoint: String) {
        val tenant = TenantContext.current() ?: return
        
        meterRegistry.counter(
            "tenant_requests_total",
            Tags.of(
                "tenant_id", tenant.tenantId,
                "tenant_tier", tenant.tier,
                "endpoint", endpoint
            )
        ).increment()
    }
    
    fun recordError(errorType: String) {
        val tenant = TenantContext.current() ?: return
        
        meterRegistry.counter(
            "tenant_errors_total",
            Tags.of(
                "tenant_id", tenant.tenantId,
                "tenant_tier", tenant.tier,
                "error_type", errorType
            )
        ).increment()
    }
    
    fun recordResourceUsage(resourceType: String, amount: Double) {
        val tenant = TenantContext.current() ?: return
        
        meterRegistry.gauge(
            "tenant_resource_usage",
            Tags.of(
                "tenant_id", tenant.tenantId,
                "tenant_tier", tenant.tier,
                "resource_type", resourceType
            ),
            amount
        )
    }
    
    fun recordLatency(operation: String, durationMs: Long) {
        val tenant = TenantContext.current() ?: return
        
        meterRegistry.timer(
            "tenant_operation_duration_seconds",
            Tags.of(
                "tenant_id", tenant.tenantId,
                "tenant_tier", tenant.tier,
                "operation", operation
            )
        ).record(Duration.ofMillis(durationMs))
    }
}
```

### Aspect-Based Tenant Metrics

```kotlin
import org.aspectj.lang.ProceedingJoinPoint
import org.aspectj.lang.annotation.Around
import org.aspectj.lang.annotation.Aspect
import org.springframework.stereotype.Component

@Aspect
@Component
class TenantMetricsAspect(
    private val tenantMetrics: TenantMetrics
) {
    
    @Around("@annotation(org.springframework.web.bind.annotation.RequestMapping)")
    fun recordTenantRequest(joinPoint: ProceedingJoinPoint): Any? {
        val startTime = System.currentTimeMillis()
        
        return try {
            val result = joinPoint.proceed()
            
            val duration = System.currentTimeMillis() - startTime
            tenantMetrics.recordRequest(joinPoint.signature.name)
            tenantMetrics.recordLatency(joinPoint.signature.name, duration)
            
            result
        } catch (e: Exception) {
            tenantMetrics.recordError(e.javaClass.simpleName)
            throw e
        }
    }
}
```

## Tenant Prometheus Queries

### Request Rate by Tenant

```promql
# Total requests per tenant
sum by (tenant_id) (rate(tenant_requests_total[5m]))

# Requests by tenant tier
sum by (tenant_tier) (rate(tenant_requests_total[5m]))

# Top 10 tenants by request volume
topk(10, sum by (tenant_id) (rate(tenant_requests_total[5m])))
```

### Error Rate by Tenant

```promql
# Error rate per tenant
sum by (tenant_id) (rate(tenant_errors_total[5m])) /
sum by (tenant_id) (rate(tenant_requests_total[5m]))

# Tenants with high error rate (>5%)
(
  sum by (tenant_id) (rate(tenant_errors_total[5m])) /
  sum by (tenant_id) (rate(tenant_requests_total[5m]))
) > 0.05
```

### Resource Usage by Tenant

```promql
# Total resource usage per tenant
sum by (tenant_id, resource_type) (tenant_resource_usage)

# Tenants exceeding quota
tenant_resource_usage > on(tenant_id) tenant_quota
```

### Latency by Tenant

```promql
# p95 latency per tenant
histogram_quantile(0.95,
  sum by (tenant_id, le) (
    rate(tenant_operation_duration_seconds_bucket[5m])
  )
)

# Tenants with high latency (>1s)
histogram_quantile(0.95,
  sum by (tenant_id, le) (
    rate(tenant_operation_duration_seconds_bucket[5m])
  )
) > 1.0
```

## Tenant Grafana Dashboards

### Tenant Overview Dashboard

```json
{
  "dashboard": {
    "title": "Tenant Overview",
    "tags": ["multi-tenant", "overview"],
    "templating": {
      "list": [
        {
          "name": "tenant_id",
          "type": "query",
          "datasource": "Prometheus",
          "query": "label_values(tenant_requests_total, tenant_id)",
          "multi": true,
          "includeAll": true
        },
        {
          "name": "tenant_tier",
          "type": "query",
          "datasource": "Prometheus",
          "query": "label_values(tenant_requests_total, tenant_tier)",
          "multi": true,
          "includeAll": true
        }
      ]
    },
    "panels": [
      {
        "title": "Request Rate by Tenant",
        "targets": [
          {
            "expr": "sum by (tenant_id) (rate(tenant_requests_total{tenant_id=~\"$tenant_id\", tenant_tier=~\"$tenant_tier\"}[5m]))"
          }
        ]
      },
      {
        "title": "Error Rate by Tenant",
        "targets": [
          {
            "expr": "sum by (tenant_id) (rate(tenant_errors_total{tenant_id=~\"$tenant_id\"}[5m])) / sum by (tenant_id) (rate(tenant_requests_total{tenant_id=~\"$tenant_id\"}[5m]))"
          }
        ]
      },
      {
        "title": "Resource Usage by Tenant",
        "targets": [
          {
            "expr": "sum by (tenant_id, resource_type) (tenant_resource_usage{tenant_id=~\"$tenant_id\"})"
          }
        ]
      }
    ]
  }
}
```

### Per-Tenant Dashboard

```json
{
  "dashboard": {
    "title": "Tenant: $tenant_id",
    "templating": {
      "list": [
        {
          "name": "tenant_id",
          "type": "query",
          "query": "label_values(tenant_requests_total, tenant_id)"
        }
      ]
    },
    "panels": [
      {
        "title": "Request Rate",
        "targets": [
          {
            "expr": "sum(rate(tenant_requests_total{tenant_id=\"$tenant_id\"}[5m])) by (endpoint)"
          }
        ]
      },
      {
        "title": "Latency (p50, p95, p99)",
        "targets": [
          {
            "expr": "histogram_quantile(0.50, sum by (le) (rate(tenant_operation_duration_seconds_bucket{tenant_id=\"$tenant_id\"}[5m])))",
            "legendFormat": "p50"
          },
          {
            "expr": "histogram_quantile(0.95, sum by (le) (rate(tenant_operation_duration_seconds_bucket{tenant_id=\"$tenant_id\"}[5m])))",
            "legendFormat": "p95"
          },
          {
            "expr": "histogram_quantile(0.99, sum by (le) (rate(tenant_operation_duration_seconds_bucket{tenant_id=\"$tenant_id\"}[5m])))",
            "legendFormat": "p99"
          }
        ]
      }
    ]
  }
}
```

## Tenant Logging

### Structured Logs with Tenant Context

```kotlin
import net.logstash.logback.argument.StructuredArguments.*
import org.slf4j.LoggerFactory

class OrderService {
    private val logger = LoggerFactory.getLogger(javaClass)
    
    fun createOrder(order: Order) {
        val tenant = TenantContext.current()
        
        logger.info(
            "Creating order",
            kv("event.action", "order.create"),
            kv("tenant.id", tenant?.tenantId),
            kv("tenant.tier", tenant?.tier),
            kv("order.id", order.id),
            kv("order.amount", order.amount)
        )
        
        try {
            processOrder(order)
            
            logger.info(
                "Order created successfully",
                kv("event.action", "order.create"),
                kv("event.outcome", "success"),
                kv("tenant.id", tenant?.tenantId),
                kv("order.id", order.id)
            )
        } catch (e: Exception) {
            logger.error(
                "Failed to create order",
                kv("event.action", "order.create"),
                kv("event.outcome", "failure"),
                kv("tenant.id", tenant?.tenantId),
                kv("order.id", order.id),
                kv("error.type", e.javaClass.simpleName),
                e
            )
            throw e
        }
    }
}
```

### Loki Queries for Tenant Logs

```logql
# All logs for specific tenant
{service_name="api-service"} | json | tenant_id="tenant-123"

# Error logs for tenant
{service_name="api-service"} | json | tenant_id="tenant-123" | log_level="ERROR"

# Tenant request rate
sum by (tenant_id) (
  rate({service_name="api-service"} | json [5m])
)

# Top tenants by log volume
topk(10,
  sum by (tenant_id) (
    count_over_time({service_name="api-service"} | json [1h])
  )
)
```

## Tenant Tracing

### Tenant Attributes in Spans

```kotlin
import io.opentelemetry.api.trace.Span

class PaymentService {
    
    fun processPayment(payment: Payment) {
        val span = Span.current()
        val tenant = TenantContext.current()
        
        // Add tenant attributes
        tenant?.let {
            span.setAttribute("tenant.id", it.tenantId)
            span.setAttribute("tenant.name", it.tenantName)
            span.setAttribute("tenant.tier", it.tier)
            span.setAttribute("tenant.region", it.region)
        }
        
        // Add business attributes
        span.setAttribute("payment.id", payment.id)
        span.setAttribute("payment.amount", payment.amount)
        span.setAttribute("payment.method", payment.method)
        
        // Process payment
        executePayment(payment)
    }
}
```

### TraceQL Queries for Tenant Traces

```traceql
# All traces for tenant
{resource.tenant.id="tenant-123"}

# Slow traces for tenant
{resource.tenant.id="tenant-123" && duration > 1s}

# Error traces for tenant
{resource.tenant.id="tenant-123" && status=error}

# Traces by tenant tier
{resource.tenant.tier="enterprise"}

# Top tenants by trace count
{} | count() by (resource.tenant.id)
```

## Per-Tenant Alerting

### Prometheus Alerting Rules

```yaml
groups:
  - name: tenant_alerts
    rules:
      # High error rate for specific tenant
      - alert: TenantHighErrorRate
        expr: |
          (
            sum by (tenant_id) (rate(tenant_errors_total[5m])) /
            sum by (tenant_id) (rate(tenant_requests_total[5m]))
          ) > 0.05
        for: 10m
        labels:
          severity: warning
          team: support
        annotations:
          summary: "High error rate for tenant {{ $labels.tenant_id }}"
          description: "Tenant {{ $labels.tenant_id }} has {{ $value | humanizePercentage }} error rate"
          dashboard: "https://grafana.example.com/d/tenant?var-tenant_id={{ $labels.tenant_id }}"
      
      # Tenant quota exceeded
      - alert: TenantQuotaExceeded
        expr: |
          tenant_resource_usage > on(tenant_id) tenant_quota
        for: 5m
        labels:
          severity: warning
          team: platform
        annotations:
          summary: "Tenant {{ $labels.tenant_id }} exceeded quota"
          description: "Tenant {{ $labels.tenant_id }} is using {{ $value }} {{ $labels.resource_type }}, exceeding quota"
      
      # High latency for tenant
      - alert: TenantHighLatency
        expr: |
          histogram_quantile(0.95,
            sum by (tenant_id, le) (
              rate(tenant_operation_duration_seconds_bucket[5m])
            )
          ) > 2.0
        for: 15m
        labels:
          severity: warning
          team: backend
        annotations:
          summary: "High latency for tenant {{ $labels.tenant_id }}"
          description: "Tenant {{ $labels.tenant_id }} p95 latency is {{ $value }}s"
      
      # Tenant-specific SLO violation
      - alert: TenantSLOViolation
        expr: |
          (
            sum by (tenant_id) (rate(tenant_requests_total{status=~"2.."}[1h])) /
            sum by (tenant_id) (rate(tenant_requests_total[1h]))
          ) < 0.999
        for: 1h
        labels:
          severity: critical
          team: sre
        annotations:
          summary: "SLO violation for tenant {{ $labels.tenant_id }}"
          description: "Tenant {{ $labels.tenant_id }} availability is {{ $value | humanizePercentage }}, below 99.9% SLO"
```

### Tenant-Specific Alert Routing

**Alertmanager Configuration**:

```yaml
route:
  receiver: 'default'
  group_by: ['alertname', 'tenant_id']
  group_wait: 30s
  group_interval: 5m
  repeat_interval: 4h
  
  routes:
    # Enterprise tier tenants - immediate notification
    - match:
        tenant_tier: enterprise
      receiver: 'enterprise-support'
      group_wait: 10s
      repeat_interval: 1h
    
    # Premium tier tenants
    - match:
        tenant_tier: premium
      receiver: 'premium-support'
      group_wait: 30s
      repeat_interval: 2h
    
    # Free tier tenants - batched notifications
    - match:
        tenant_tier: free
      receiver: 'free-support'
      group_wait: 5m
      repeat_interval: 12h

receivers:
  - name: 'enterprise-support'
    slack_configs:
      - channel: '#enterprise-alerts'
        title: 'Enterprise Tenant Alert'
    pagerduty_configs:
      - service_key: 'enterprise-key'
  
  - name: 'premium-support'
    slack_configs:
      - channel: '#premium-alerts'
  
  - name: 'free-support'
    email_configs:
      - to: 'support@example.com'
```

## Tenant Resource Tracking

### Track API Usage

```kotlin
@Component
class TenantUsageTracker(
    private val tenantMetrics: TenantMetrics,
    private val usageRepository: UsageRepository
) {
    
    @Scheduled(fixedRate = 60000) // Every minute
    fun recordUsage() {
        val tenants = tenantService.getAllTenants()
        
        tenants.forEach { tenant ->
            val usage = calculateUsage(tenant.id)
            
            // Record in database
            usageRepository.save(UsageRecord(
                tenantId = tenant.id,
                timestamp = Instant.now(),
                apiCalls = usage.apiCalls,
                dataTransferBytes = usage.dataTransferBytes,
                storageBytes = usage.storageBytes,
                computeSeconds = usage.computeSeconds
            ))
            
            // Record metrics
            tenantMetrics.recordResourceUsage("api_calls", usage.apiCalls.toDouble())
            tenantMetrics.recordResourceUsage("data_transfer_bytes", usage.dataTransferBytes.toDouble())
            tenantMetrics.recordResourceUsage("storage_bytes", usage.storageBytes.toDouble())
        }
    }
}
```

### Usage Dashboard

```json
{
  "dashboard": {
    "title": "Tenant Resource Usage",
    "panels": [
      {
        "title": "API Calls by Tenant",
        "targets": [
          {
            "expr": "sum by (tenant_id) (increase(tenant_requests_total[24h]))"
          }
        ]
      },
      {
        "title": "Data Transfer by Tenant",
        "targets": [
          {
            "expr": "sum by (tenant_id) (tenant_resource_usage{resource_type=\"data_transfer_bytes\"})"
          }
        ]
      },
      {
        "title": "Storage Usage by Tenant",
        "targets": [
          {
            "expr": "sum by (tenant_id) (tenant_resource_usage{resource_type=\"storage_bytes\"})"
          }
        ]
      }
    ]
  }
}
```

## Best Practices

### 1. Always Include Tenant Context

Ensure tenant ID is in:

- Logs (MDC)
- Metrics (labels)
- Traces (span attributes)
- Baggage (cross-service)

### 2. Use Consistent Tenant Labels

```
tenant.id
tenant.name
tenant.tier
tenant.region
```

### 3. Implement Tenant Isolation

- Separate dashboards per tenant
- Tenant-specific alerts
- Per-tenant SLOs

### 4. Monitor Tenant Health

- Request rate
- Error rate
- Latency
- Resource usage
- Quota compliance

### 5. Provide Tenant Self-Service

- Tenant-specific dashboards
- Usage reports
- Performance metrics
- Cost allocation

## References

- [Multi-Tenant Observability Patterns](https://grafana.com/blog/2025/09/18/single-tenant-vs-multi-tenant-architecture-with-grafana-cloud-how-to-choose-the-right-approach/)
- [Prometheus Multi-Tenancy](https://prometheus.io/docs/prometheus/latest/configuration/configuration/#remote_write)
- [Loki Multi-Tenancy](https://grafana.com/docs/loki/latest/operations/multi-tenancy/)
- [Tempo Multi-Tenancy](https://grafana.com/docs/tempo/latest/operations/multitenancy/)
