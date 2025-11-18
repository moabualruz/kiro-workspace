# Tempo Distributed Tracing

## Overview

This guide covers Grafana Tempo for distributed tracing, including span design, sampling strategies, and trace-to-metrics correlation.

## Tempo Fundamentals

Tempo is a high-scale, cost-effective distributed tracing backend that:

- Stores traces efficiently using object storage (S3, GCS, Azure Blob)
- Integrates seamlessly with Grafana, Loki, and Prometheus
- Supports OpenTelemetry, Jaeger, and Zipkin formats
- Provides TraceQL for powerful trace queries

## Span Design Best Practices

### Span Hierarchy

```
Root Span: HTTP GET /api/orders/123
├── Child Span: Validate Request
├── Child Span: Query Database
│   ├── Grandchild: Connect to DB
│   └── Grandchild: Execute Query
├── Child Span: Call Payment Service
│   ├── Grandchild: HTTP POST /payments
│   └── Grandchild: Process Response
└── Child Span: Send Notification
```

### Span Attributes

**Required Attributes**:

```kotlin
span.setAttribute(SemanticAttributes.HTTP_METHOD, "GET")
span.setAttribute(SemanticAttributes.HTTP_URL, "/api/orders/123")
span.setAttribute(SemanticAttributes.HTTP_STATUS_CODE, 200)
span.setAttribute(SemanticAttributes.SERVICE_NAME, "order-service")
```

**Business Context**:

```kotlin
span.setAttribute("order.id", orderId)
span.setAttribute("order.type", orderType)
span.setAttribute("tenant.id", tenantId)
span.setAttribute("user.id", userId)
```

**Performance Metrics**:

```kotlin
span.setAttribute("db.query.duration_ms", queryDuration)
span.setAttribute("cache.hit", cacheHit)
span.setAttribute("retry.count", retryCount)
```

### Span Events

Use events for significant operations within a span:

```kotlin
span.addEvent("cache_miss")
span.addEvent("database_query_started")
span.addEvent("payment_validated", Attributes.of(
    AttributeKey.stringKey("payment.method"), "credit_card",
    AttributeKey.doubleKey("payment.amount"), 99.99
))
span.addEvent("notification_sent", Attributes.of(
    AttributeKey.stringKey("notification.type"), "email",
    AttributeKey.stringKey("notification.recipient"), userId
))
```

### Span Status

```kotlin
import io.opentelemetry.api.trace.StatusCode

try {
    // Operation
    span.setStatus(StatusCode.OK)
} catch (e: ValidationException) {
    // Client error - not a span error
    span.setStatus(StatusCode.OK)
    span.setAttribute("validation.failed", true)
    span.setAttribute("validation.error", e.message)
} catch (e: Exception) {
    // Server error - mark span as error
    span.setStatus(StatusCode.ERROR, "Operation failed: ${e.message}")
    span.recordException(e)
}
```

## Sampling Strategies

### 1. Always On (Development)

Sample 100% of traces:

```yaml
otel:
  traces:
    sampler: always_on
```

### 2. Probability-Based (Production)

Sample a percentage of traces:

```yaml
otel:
  traces:
    sampler: traceidratio
    sampler.arg: 0.1  # 10% sampling
```

### 3. Parent-Based (Recommended)

Respect parent span's sampling decision:

```yaml
otel:
  traces:
    sampler: parentbased_traceidratio
    sampler.arg: 0.1  # 10% sampling for root spans
```

### 4. Tail-Based Sampling

Sample based on trace characteristics (errors, latency):

**Tempo Configuration** (`tempo.yaml`):

```yaml
overrides:
  defaults:
    metrics_generator:
      processors:
        - service-graphs
        - span-metrics
      
      # Tail sampling
      tail_sampling:
        enabled: true
        policies:
          # Always sample errors
          - type: status_code
            status_code:
              status_codes: [ERROR]
          
          # Always sample slow traces
          - type: latency
            latency:
              threshold_ms: 1000
          
          # Sample 10% of successful fast traces
          - type: probabilistic
            probabilistic:
              sampling_percentage: 10
```

### 5. Adaptive Sampling

Adjust sampling rate based on traffic:

```kotlin
import io.opentelemetry.sdk.trace.samplers.Sampler
import io.opentelemetry.sdk.trace.samplers.SamplingResult

class AdaptiveSampler(
    private val metricsService: MetricsService
) : Sampler {
    
    override fun shouldSample(
        parentContext: Context,
        traceId: String,
        name: String,
        spanKind: SpanKind,
        attributes: Attributes,
        parentLinks: List<LinkData>
    ): SamplingResult {
        val currentLoad = metricsService.getCurrentLoad()
        
        val samplingRate = when {
            currentLoad < 0.5 -> 1.0    // Low load: 100%
            currentLoad < 0.8 -> 0.5    // Medium load: 50%
            currentLoad < 0.95 -> 0.1   // High load: 10%
            else -> 0.01                // Very high load: 1%
        }
        
        return if (Math.random() < samplingRate) {
            SamplingResult.recordAndSample()
        } else {
            SamplingResult.drop()
        }
    }
    
    override fun getDescription(): String = "AdaptiveSampler"
}
```

## TraceQL Queries

### Basic Queries

**Find Traces by Service**:

```traceql
{service.name="order-service"}
```

**Find Traces with Errors**:

```traceql
{status=error}
```

**Find Slow Traces**:

```traceql
{duration > 1s}
```

**Combine Conditions**:

```traceql
{service.name="order-service" && status=error && duration > 500ms}
```

### Span Queries

**Find Spans by Name**:

```traceql
{span.name="GET /api/orders"}
```

**Find Spans with Specific Attribute**:

```traceql
{span.http.status_code=500}
```

**Find Database Queries**:

```traceql
{span.db.system="postgresql"}
```

### Multi-Tenant Queries

**Traces for Specific Tenant**:

```traceql
{resource.tenant.id="tenant-123"}
```

**Top Tenants by Trace Count**:

```traceql
{} | count() by (resource.tenant.id)
```

**Tenant Error Rate**:

```traceql
{resource.tenant.id="tenant-123" && status=error}
```

### Advanced Queries

**Find Traces with Specific User Journey**:

```traceql
{
  resource.service.name="api-gateway" &&
  span.http.route="/api/orders" &&
  span.http.method="POST"
} | select(span.user.id, span.order.id, duration)
```

**Find Traces with Cache Misses**:

```traceql
{span.cache.hit=false}
```

**Find Traces with Retries**:

```traceql
{span.retry.count > 0}
```

## Trace-to-Metrics Correlation

### Span Metrics

Tempo can generate RED metrics from spans:

**Tempo Configuration**:

```yaml
metrics_generator:
  registry:
    external_labels:
      source: tempo
  
  storage:
    path: /var/tempo/wal
    remote_write:
      - url: http://prometheus:9090/api/v1/write
        send_exemplars: true
  
  processor:
    service_graphs:
      dimensions:
        - tenant.id
        - service.name
    
    span_metrics:
      dimensions:
        - tenant.id
        - http.method
        - http.status_code
      
      # Generate histograms
      histogram_buckets: [0.1, 0.5, 1, 2, 5, 10]
```

### Generated Metrics

**Request Rate**:

```promql
rate(traces_spanmetrics_calls_total{service="order-service"}[5m])
```

**Error Rate**:

```promql
rate(traces_spanmetrics_calls_total{service="order-service", status_code="STATUS_CODE_ERROR"}[5m])
```

**Latency (p95)**:

```promql
histogram_quantile(0.95,
  rate(traces_spanmetrics_latency_bucket{service="order-service"}[5m])
)
```

### Exemplars

Link metrics to traces using exemplars:

```kotlin
import io.micrometer.core.instrument.Timer
import io.opentelemetry.api.trace.Span

@Service
class OrderService(
    private val meterRegistry: MeterRegistry
) {
    private val orderTimer = Timer.builder("order_processing_duration")
        .publishPercentileHistogram()
        .register(meterRegistry)
    
    fun processOrder(order: Order) {
        val span = Span.current()
        val traceId = span.spanContext.traceId
        
        orderTimer.record {
            // Process order
            executeOrder(order)
        }
        
        // Exemplar is automatically linked to trace
    }
}
```

**Query with Exemplars in Grafana**:

```promql
histogram_quantile(0.95,
  rate(order_processing_duration_bucket[5m])
)
```

Click on exemplar point → Jump to trace in Tempo

## Grafana Integration

### Tempo Datasource Configuration

```yaml
apiVersion: 1

datasources:
  - name: Tempo
    type: tempo
    access: proxy
    url: http://tempo:3200
    jsonData:
      # Trace to logs
      tracesToLogs:
        datasourceUid: loki
        tags: ['trace_id', 'span_id']
        mappedTags:
          - key: 'service.name'
            value: 'service_name'
        spanStartTimeShift: '-1m'
        spanEndTimeShift: '1m'
        filterByTraceID: true
      
      # Trace to metrics
      tracesToMetrics:
        datasourceUid: prometheus
        tags:
          - key: 'service.name'
            value: 'job'
        queries:
          - name: 'Request Rate'
            query: 'rate(http_requests_total{job="$${__tags.job}"}[5m])'
          - name: 'Error Rate'
            query: 'rate(http_requests_total{job="$${__tags.job}", status=~"5.."}[5m])'
      
      # Service map
      serviceMap:
        datasourceUid: prometheus
      
      # Node graph
      nodeGraph:
        enabled: true
      
      # Search
      search:
        hide: false
      
      # Loki search
      lokiSearch:
        datasourceUid: loki
```

### Trace Panel

```json
{
  "type": "traces",
  "title": "Distributed Traces",
  "targets": [
    {
      "datasource": "Tempo",
      "queryType": "traceql",
      "query": "{service.name=\"$service\" && duration > $min_duration}"
    }
  ]
}
```

### Service Graph

```json
{
  "type": "nodeGraph",
  "title": "Service Dependencies",
  "targets": [
    {
      "datasource": "Tempo",
      "queryType": "serviceMap"
    }
  ]
}
```

## Performance Optimization

### 1. Sampling Strategy

- **Development**: 100% sampling
- **Staging**: 50% sampling
- **Production (low traffic)**: 20-50% sampling
- **Production (high traffic)**: 5-10% sampling

### 2. Span Attribute Limits

```yaml
otel:
  traces:
    exporter:
      batch:
        max_queue_size: 2048
        max_export_batch_size: 512
        schedule_delay: 5000
  
  span_limits:
    max_attributes: 128
    max_events: 128
    max_links: 128
    max_attribute_value_length: 1024
```

### 3. Storage Configuration

**Tempo Configuration**:

```yaml
storage:
  trace:
    backend: s3
    s3:
      bucket: tempo-traces
      endpoint: s3.amazonaws.com
    
    # Block configuration
    block:
      bloom_filter_false_positive: 0.01
      index_downsample_bytes: 1000000
      encoding: zstd
    
    # WAL configuration
    wal:
      path: /var/tempo/wal
      encoding: snappy
    
    # Cache configuration
    cache:
      background:
        writeback_goroutines: 10
      
      memcached:
        host: memcached:11211
        timeout: 500ms
```

### 4. Query Optimization

```traceql
# ✅ Fast: Specific time range and filters
{service.name="order-service" && duration > 1s} | limit 100

# ❌ Slow: No filters, large time range
{}
```

## Troubleshooting

### Traces Not Appearing

1. **Check OTLP endpoint**:

```bash
curl -v http://tempo:4318/v1/traces
```

2. **Verify sampling** (ensure not set to `always_off`)

3. **Check Tempo logs**:

```bash
docker logs tempo
```

### Missing Spans

1. **Verify context propagation**:

```kotlin
val context = Context.current()
logger.debug("Current context: ${context}")
```

2. **Check parent-child relationships**:

```kotlin
val span = Span.current()
logger.debug("Span context: ${span.spanContext}")
```

### High Storage Usage

1. **Reduce sampling rate**
2. **Configure retention**:

```yaml
compactor:
  compaction:
    block_retention: 720h  # 30 days
```

3. **Enable compression**:

```yaml
storage:
  trace:
    block:
      encoding: zstd  # Better compression than snappy
```

## Best Practices

### 1. Use Semantic Conventions

```kotlin
import io.opentelemetry.semconv.SemanticAttributes

span.setAttribute(SemanticAttributes.HTTP_METHOD, "GET")
span.setAttribute(SemanticAttributes.HTTP_STATUS_CODE, 200)
span.setAttribute(SemanticAttributes.DB_SYSTEM, "postgresql")
```

### 2. Add Business Context

```kotlin
span.setAttribute("tenant.id", tenantId)
span.setAttribute("order.id", orderId)
span.setAttribute("order.type", orderType)
span.setAttribute("payment.method", paymentMethod)
```

### 3. Use Span Events for Milestones

```kotlin
span.addEvent("order_validated")
span.addEvent("payment_processed")
span.addEvent("notification_sent")
```

### 4. Set Appropriate Span Names

```kotlin
// ✅ Good: Descriptive, low cardinality
"GET /api/orders/:id"
"ProcessPayment"
"QueryDatabase"

// ❌ Bad: High cardinality
"GET /api/orders/12345"
"ProcessPayment-user-abc-123"
```

### 5. Link Related Traces

```kotlin
val parentSpan = Span.current()
val link = Link.create(parentSpan.spanContext)

val newSpan = tracer.spanBuilder("AsyncOperation")
    .addLink(link)
    .startSpan()
```

## References

- [Grafana Tempo Documentation](https://grafana.com/docs/tempo/latest/)
- [TraceQL Documentation](https://grafana.com/docs/tempo/latest/traceql/)
- [Tempo Metrics Generator](https://grafana.com/docs/tempo/latest/metrics-from-traces/)
- [OpenTelemetry Semantic Conventions](https://opentelemetry.io/docs/specs/semconv/)
