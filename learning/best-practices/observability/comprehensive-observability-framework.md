# Comprehensive Observability Framework

**Last Updated**: November 2025  
**Research Sources**: Grafana 2025 observability stack, OpenTelemetry best practices, CNCF observability patterns

---

## Overview

Observability is the ability to understand system behavior through external outputs (logs, metrics, traces). This framework provides a comprehensive approach to implementing observability across all languages and platforms using OpenTelemetry, Prometheus, Grafana, Loki, and Tempo.

**Core Principle**: Observability is not optional—it's essential for understanding, debugging, and optimizing production systems.

---

## Table of Contents

1. [Three Pillars of Observability](#three-pillars-of-observability)
2. [OpenTelemetry Foundation](#opentelemetry-foundation)
3. [Structured Logging with Loki](#structured-logging-with-loki)
4. [Metrics Collection with Prometheus](#metrics-collection-with-prometheus)
5. [Distributed Tracing with Tempo](#distributed-tracing-with-tempo)
6. [Grafana Dashboards](#grafana-dashboards)
7. [Tenant-Aware Observability](#tenant-aware-observability)
8. [Language-Specific Implementations](#language-specific-implementations)
9. [Related Resources](#related-resources)

---

## Three Pillars of Observability

### Pillar 1: Logs

**Purpose**: Record discrete events and state changes

**Characteristics**:
- Unstructured or structured text
- Timestamped events
- Often high volume
- Useful for debugging specific issues

**Best Practices**:
- Use structured JSON logging
- Include correlation IDs
- Avoid logging sensitive data
- Use appropriate log levels (DEBUG, INFO, WARN, ERROR)

---

### Pillar 2: Metrics

**Purpose**: Measure system behavior over time

**Characteristics**:
- Numeric values
- Time-series data
- Aggregatable
- Lower volume than logs

**Best Practices**:
- Use meaningful metric names
- Add relevant labels/tags
- Avoid high cardinality labels
- Set appropriate collection intervals

---

### Pillar 3: Traces

**Purpose**: Track requests through distributed systems

**Characteristics**:
- Request-scoped context
- Hierarchical spans
- Shows latency and dependencies
- Enables root cause analysis

**Best Practices**:
- Trace critical paths
- Include business context
- Use consistent span naming
- Implement sampling strategies

---

## OpenTelemetry Foundation

OpenTelemetry is the industry standard for collecting observability data.

### Core Components

**Instrumentation**: Code that emits observability data
**Exporters**: Send data to backends (Prometheus, Loki, Tempo)
**Collectors**: Receive, process, and forward data
**SDKs**: Language-specific implementations

### Installation

**Kotlin/Spring Boot**:
```gradle
dependencies {
    implementation 'io.opentelemetry:opentelemetry-api:1.32.0'
    implementation 'io.opentelemetry:opentelemetry-sdk:1.32.0'
    implementation 'io.opentelemetry.instrumentation:opentelemetry-spring-boot-starter:2.0.0'
    implementation 'io.opentelemetry.exporter:opentelemetry-exporter-otlp:1.32.0'
}
```

**TypeScript/Node.js**:
```bash
npm install @opentelemetry/api @opentelemetry/sdk-node @opentelemetry/auto
npm install @opentelemetry/exporter-trace-otlp-http @opentelemetry/exporter-metrics-otlp-http
```

**Python**:
```bash
pip install opentelemetry-api opentelemetry-sdk opentelemetry-exporter-otlp
```

**Go**:
```bash
go get go.opentelemetry.io/otel
go get go.opentelemetry.io/otel/exporters/otlp/otlptrace/otlptracehttp
```

---

## Structured Logging with Loki

Loki is a log aggregation system optimized for Grafana.

### Structured Logging Format

Use JSON format with consistent fields:

```json
{
  "timestamp": "2025-11-24T10:30:00Z",
  "level": "INFO",
  "logger": "com.example.UserService",
  "message": "User created successfully",
  "user_id": "user-123",
  "tenant_id": "tenant-abc",
  "correlation_id": "req-456",
  "duration_ms": 145,
  "service": "user-service",
  "environment": "production"
}
```

### Language-Specific Implementations

**Kotlin/Spring Boot with Logback**:
```xml
<!-- logback-spring.xml -->
<configuration>
    <appender name="STDOUT" class="ch.qos.logback.core.ConsoleAppender">
        <encoder class="net.logstash.logback.encoder.LogstashEncoder">
            <customFields>{"service":"user-service","environment":"production"}</customFields>
        </encoder>
    </appender>
    
    <root level="INFO">
        <appender-ref ref="STDOUT"/>
    </root>
</configuration>
```

**TypeScript/Node.js with Winston**:
```typescript
import winston from 'winston';

const logger = winston.createLogger({
    format: winston.format.combine(
        winston.format.timestamp(),
        winston.format.json()
    ),
    defaultMeta: {
        service: 'user-service',
        environment: process.env.NODE_ENV
    },
    transports: [
        new winston.transports.Console()
    ]
});

logger.info('User created successfully', {
    user_id: 'user-123',
    tenant_id: 'tenant-abc',
    correlation_id: 'req-456',
    duration_ms: 145
});
```

**Python with structlog**:
```python
import structlog

structlog.configure(
    processors=[
        structlog.processors.TimeStamper(fmt="iso"),
        structlog.processors.JSONRenderer()
    ],
    context_class=dict,
    logger_factory=structlog.PrintLoggerFactory(),
)

logger = structlog.get_logger()

logger.info(
    "user_created",
    user_id="user-123",
    tenant_id="tenant-abc",
    correlation_id="req-456",
    duration_ms=145
)
```

**Go with zap**:
```go
import "go.uber.org/zap"

logger, _ := zap.NewProduction()
defer logger.Sync()

logger.Info("user created",
    zap.String("user_id", "user-123"),
    zap.String("tenant_id", "tenant-abc"),
    zap.String("correlation_id", "req-456"),
    zap.Int("duration_ms", 145),
)
```

### Loki Configuration

```yaml
# loki-config.yaml
auth_enabled: false

ingester:
  chunk_idle_period: 3m
  chunk_retain_period: 1m
  max_chunk_age: 1h
  chunk_encoding: snappy

limits_config:
  enforce_metric_name: false
  reject_old_samples: true
  reject_old_samples_max_age: 168h

schema_config:
  configs:
    - from: 2020-10-24
      store: boltdb-shipper
      object_store: filesystem
      schema: v11
      index:
        prefix: index_
        period: 24h

server:
  http_listen_port: 3100
  log_level: info
```

---

## Metrics Collection with Prometheus

Prometheus collects and stores time-series metrics.

### Metric Types

**Counter**: Monotonically increasing value
```kotlin
val requestCounter = Counter.builder("http_requests_total")
    .description("Total HTTP requests")
    .labelNames("method", "status", "tenant_id")
    .register()

requestCounter.labels("GET", "200", "tenant-abc").inc()
```

**Gauge**: Value that can go up or down
```kotlin
val activeConnections = Gauge.builder("active_connections")
    .description("Active WebSocket connections")
    .labelNames("tenant_id")
    .register()

activeConnections.labels("tenant-abc").set(42.0)
```

**Histogram**: Distribution of values
```kotlin
val requestDuration = Histogram.builder("http_request_duration_seconds")
    .description("HTTP request duration")
    .labelNames("method", "status")
    .buckets(0.001, 0.01, 0.1, 1.0, 5.0)
    .register()

requestDuration.labels("GET", "200").observe(0.145)
```

### Prometheus Configuration

```yaml
# prometheus.yml
global:
  scrape_interval: 15s
  evaluation_interval: 15s

scrape_configs:
  - job_name: 'spring-boot'
    static_configs:
      - targets: ['localhost:8080']
    metrics_path: '/actuator/prometheus'
    
  - job_name: 'node-app'
    static_configs:
      - targets: ['localhost:9090']
    metrics_path: '/metrics'
```

### Key Metrics to Collect

**Application Metrics**:
- Request count (by method, status, endpoint)
- Request duration (p50, p95, p99)
- Error rate
- Active connections
- Database query duration
- Cache hit rate

**Business Metrics**:
- User registrations
- Transactions processed
- Revenue
- Feature usage

**Infrastructure Metrics**:
- CPU usage
- Memory usage
- Disk usage
- Network I/O

---

## Distributed Tracing with Tempo

Tempo stores and queries traces from OpenTelemetry.

### Trace Structure

```
Trace (request-abc123)
├── Span: HTTP GET /api/users (0-100ms)
│   ├── Span: Database query (10-50ms)
│   │   └── Span: Connection pool (10-15ms)
│   └── Span: Cache lookup (60-80ms)
└── Span: Response serialization (90-100ms)
```

### Span Attributes

```kotlin
val span = tracer.spanBuilder("database_query")
    .setAttribute("db.system", "postgresql")
    .setAttribute("db.name", "saas_db")
    .setAttribute("db.statement", "SELECT * FROM users WHERE tenant_id = ?")
    .setAttribute("db.rows_affected", 42)
    .setAttribute("tenant_id", "tenant-abc")
    .startSpan()

span.use {
    // Execute query
}
```

### Sampling Strategy

**Recommended Approach**:
- Sample 100% of errors
- Sample 10% of successful requests
- Sample 100% of slow requests (>1s)

```kotlin
@Configuration
class TracingConfig {
    @Bean
    fun sampler(): Sampler {
        return Sampler.composite(
            Sampler.alwaysOn(), // Errors
            Sampler.traceIdRatioBased(0.1), // 10% of successful
            Sampler.alwaysOn() // Slow requests
        )
    }
}
```

### Tempo Configuration

```yaml
# tempo-config.yaml
server:
  http_listen_port: 3200

distributor:
  receivers:
    otlp:
      protocols:
        grpc:
          endpoint: 0.0.0.0:4317
        http:
          endpoint: 0.0.0.0:4318

ingester:
  trace_idle_period: 10s
  max_block_duration: 5m

storage:
  trace:
    backend: local
    local:
      path: /var/tempo/traces
    wal:
      path: /var/tempo/wal
```

---

## Grafana Dashboards

Grafana visualizes logs, metrics, and traces.

### Dashboard Best Practices

1. **Organize by Service**: One dashboard per service
2. **Include Key Metrics**: Request rate, latency, error rate
3. **Add Alerts**: Visual indicators for anomalies
4. **Use Consistent Colors**: Green for good, red for bad
5. **Include Runbooks**: Links to troubleshooting guides

### Example Dashboard JSON

```json
{
  "dashboard": {
    "title": "User Service",
    "panels": [
      {
        "title": "Request Rate",
        "targets": [
          {
            "expr": "rate(http_requests_total{service='user-service'}[5m])"
          }
        ],
        "type": "graph"
      },
      {
        "title": "Error Rate",
        "targets": [
          {
            "expr": "rate(http_requests_total{service='user-service',status=~'5..'}[5m])"
          }
        ],
        "type": "graph"
      },
      {
        "title": "Request Duration (p95)",
        "targets": [
          {
            "expr": "histogram_quantile(0.95, http_request_duration_seconds{service='user-service'})"
          }
        ],
        "type": "graph"
      }
    ]
  }
}
```

---

## Tenant-Aware Observability

### Tenant Context in Logs

Include tenant ID in all logs:

```kotlin
MDC.put("tenant_id", tenantId)
logger.info("User created")
// Output: {"tenant_id": "tenant-abc", "message": "User created"}
MDC.remove("tenant_id")
```

### Tenant Context in Metrics

Add tenant ID as label:

```kotlin
requestCounter.labels("GET", "200", tenantId).inc()
```

### Tenant Context in Traces

Add tenant ID as span attribute:

```kotlin
span.setAttribute("tenant_id", tenantId)
```

### Tenant-Specific Dashboards

Create dashboards filtered by tenant:

```json
{
  "dashboard": {
    "title": "Tenant: ${tenant_id}",
    "templating": {
      "list": [
        {
          "name": "tenant_id",
          "type": "query",
          "datasource": "Prometheus",
          "query": "label_values(http_requests_total, tenant_id)"
        }
      ]
    },
    "panels": [
      {
        "targets": [
          {
            "expr": "rate(http_requests_total{tenant_id='$tenant_id'}[5m])"
          }
        ]
      }
    ]
  }
}
```

---

## Language-Specific Implementations

### Kotlin/Spring Boot

**Dependencies**:
```gradle
implementation 'io.opentelemetry.instrumentation:opentelemetry-spring-boot-starter'
implementation 'io.micrometer:micrometer-registry-prometheus'
implementation 'net.logstash.logback:logstash-logback-encoder'
```

**Configuration**:
```yaml
# application.yml
management:
  endpoints:
    web:
      exposure:
        include: prometheus
  metrics:
    export:
      prometheus:
        enabled: true
  tracing:
    sampling:
      probability: 0.1
```

### TypeScript/Node.js

**Setup**:
```typescript
import { NodeSDK } from '@opentelemetry/sdk-node';
import { getNodeAutoInstrumentations } from '@opentelemetry/auto-instrumentations-node';
import { OTLPTraceExporter } from '@opentelemetry/exporter-trace-otlp-http';

const sdk = new NodeSDK({
    traceExporter: new OTLPTraceExporter({
        url: 'http://localhost:4318/v1/traces'
    }),
    instrumentations: [getNodeAutoInstrumentations()]
});

sdk.start();
```

### Python

**Setup**:
```python
from opentelemetry import trace
from opentelemetry.exporter.otlp.proto.http.trace_exporter import OTLPSpanExporter
from opentelemetry.sdk.trace import TracerProvider
from opentelemetry.sdk.trace.export import BatchSpanProcessor

otlp_exporter = OTLPSpanExporter(endpoint="http://localhost:4318/v1/traces")
trace.set_tracer_provider(TracerProvider())
trace.get_tracer_provider().add_span_processor(BatchSpanProcessor(otlp_exporter))

tracer = trace.get_tracer(__name__)
```

### Go

**Setup**:
```go
import (
    "go.opentelemetry.io/otel"
    "go.opentelemetry.io/otel/exporters/otlp/otlptrace/otlptracehttp"
    "go.opentelemetry.io/otel/sdk/trace"
)

exporter, _ := otlptracehttp.New(ctx, otlptracehttp.WithEndpoint("localhost:4318"))
tp := trace.NewTracerProvider(trace.WithBatcher(exporter))
otel.SetTracerProvider(tp)

tracer := otel.Tracer("my-service")
```

---

## Related Resources

### Workspace Steering Rules
- [observability.md](.ai/control-sack/observability.md) - Observability guidance
- [security-compliance.md](.ai/control-sack/security-compliance.md) - Secure observability
- [architecture-standards.md](.ai/control-sack/architecture-standards.md) - Architecture considerations

### Workspace Specs
- [enterprise-workspace-enhancement](.ai/specs/enterprise-workspace-enhancement/requirements.md) - Enterprise observability
- [rust-cli-guide](.ai/specs/rust-cli-guide/requirements.md) - CLI observability

### External Resources
- [OpenTelemetry Documentation](https://opentelemetry.io/docs/)
- [Grafana Observability Stack](https://grafana.com/blog/2025/05/20/opentelemetry-with-prometheus-better-integration-through-resource-attribute-promotion/)
- [Prometheus Best Practices](https://prometheus.io/docs/practices/naming/)
- [Loki Documentation](https://grafana.com/docs/loki/latest/)
- [Tempo Documentation](https://grafana.com/docs/tempo/latest/)

---

## Summary

Implement observability systematically:

1. **Start with Logs**: Structured JSON logging with correlation IDs
2. **Add Metrics**: Key application and business metrics
3. **Add Traces**: Distributed tracing for request flows
4. **Visualize**: Grafana dashboards for monitoring
5. **Alert**: Set up alerts for anomalies
6. **Iterate**: Continuously improve based on insights

Use OpenTelemetry as the foundation for all observability data collection, ensuring consistency across all languages and platforms.
