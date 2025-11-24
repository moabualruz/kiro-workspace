---
inclusion: always
title: Observability and Monitoring
description: Comprehensive guide to observability, logging, metrics, and tracing
version: 1.0.0
---

# Observability and Monitoring

## Overview

This workspace provides comprehensive observability patterns and implementation guides. Use these resources to implement logging, metrics, tracing, and monitoring in your applications.

## Core Observability Pillars

### Logging

**Loki Logging Guide**: [knowledge-base/observability/loki-logging.md](../../knowledge-base/observability/loki-logging.md)

**Key Concepts**:

- Structured logging
- Log levels (DEBUG, INFO, WARN, ERROR)
- Log aggregation
- Log retention policies

**Best Practices**:

- Use structured JSON logs
- Include correlation IDs
- Avoid logging sensitive data
- Use appropriate log levels

### Metrics

**Prometheus Metrics Guide**: [knowledge-base/observability/prometheus-metrics.md](../../knowledge-base/observability/prometheus-metrics.md)

**Key Concepts**:

- Counter: Monotonically increasing values
- Gauge: Values that can go up or down
- Histogram: Distribution of values
- Summary: Similar to histogram with quantiles

**Best Practices**:

- Use meaningful metric names
- Add relevant labels
- Avoid high cardinality labels
- Set appropriate buckets for histograms

### Tracing

**Tempo Tracing Guide**: [knowledge-base/observability/tempo-tracing.md](../../knowledge-base/observability/tempo-tracing.md)

**Key Concepts**:

- Distributed tracing
- Spans and traces
- Parent-child relationships
- Trace sampling

**Best Practices**:

- Trace critical paths
- Include business context
- Use consistent span naming
- Implement sampling strategies

## OpenTelemetry Integration

### Spring Boot Integration

**Implementation Guide**: [knowledge-base/observability/opentelemetry-spring-boot.md](../../knowledge-base/observability/opentelemetry-spring-boot.md)

**Features**:

- Auto-instrumentation
- Manual instrumentation
- Custom metrics
- Trace propagation

### Flutter Integration

**Implementation Guide**: [knowledge-base/observability/opentelemetry-flutter.md](../../knowledge-base/observability/opentelemetry-flutter.md)

**Features**:

- Mobile app tracing
- Performance monitoring
- Crash reporting
- User session tracking

## Context Propagation

**Context Propagation Guide**: [knowledge-base/observability/context-propagation.md](../../knowledge-base/observability/context-propagation.md)

**Key Concepts**:

- W3C Trace Context
- Baggage propagation
- Cross-service correlation
- Header injection/extraction

**Implementation**:

```typescript
// Inject trace context into HTTP headers
const headers = {
  'traceparent': `00-${traceId}-${spanId}-01`,
  'tracestate': `tenant=${tenantId}`,
};

// Extract trace context from incoming request
const traceContext = extractTraceContext(request.headers);
```

## Correlation IDs

**Correlation ID Guide**: [knowledge-base/observability/correlation-ids.md](../../knowledge-base/observability/correlation-ids.md)

**Purpose**:

- Track requests across services
- Correlate logs, metrics, and traces
- Debug distributed systems
- Audit trail

**Best Practices**:

- Generate at API gateway
- Propagate through all services
- Include in all logs
- Return in error responses

**Example**:

```typescript
// Generate correlation ID
const correlationId = uuidv4();

// Add to logger context
logger.setContext({ correlationId });

// Include in HTTP headers
headers['X-Correlation-ID'] = correlationId;

// Log with correlation ID
logger.info('User created', { 
  correlationId, 
  userId: user.id 
});
```

## Multi-Tenant Observability

**Tenant-Aware Observability Guide**: [knowledge-base/observability/tenant-aware-observability.md](../../knowledge-base/observability/tenant-aware-observability.md)

**Key Concepts**:

- Tenant isolation in logs
- Per-tenant metrics
- Tenant-specific dashboards
- Cross-tenant analytics

**Implementation**:

```typescript
// Add tenant context to all logs
logger.setContext({ 
  tenantId: currentTenant.id,
  tenantName: currentTenant.name 
});

// Create tenant-specific metrics
const requestCounter = new Counter({
  name: 'http_requests_total',
  help: 'Total HTTP requests',
  labelNames: ['tenant_id', 'method', 'status']
});

requestCounter.inc({ 
  tenant_id: tenantId, 
  method: 'GET', 
  status: 200 
});
```

## Grafana Dashboards

**Grafana Dashboard Guide**: [knowledge-base/observability/grafana-dashboards.md](../../knowledge-base/observability/grafana-dashboards.md)

**Dashboard Examples**: [knowledge-base/observability/grafana-examples/](../../knowledge-base/observability/grafana-examples/)

**Key Dashboard Types**:

- Application performance
- Infrastructure monitoring
- Business metrics
- Error tracking
- User analytics

**Best Practices**:

- Use consistent naming
- Group related panels
- Add helpful descriptions
- Set appropriate time ranges
- Configure alerts

## Real-Time Communication Observability

**Observability Metrics Guide**: [knowledge-base/real-time-communication/observability-metrics.md](../../knowledge-base/real-time-communication/observability-metrics.md)

**Key Metrics**:

- WebSocket connection count
- Message throughput
- Message latency
- Connection duration
- Error rates

**Implementation**:

```typescript
// Track WebSocket connections
const wsConnections = new Gauge({
  name: 'websocket_connections',
  help: 'Active WebSocket connections',
  labelNames: ['tenant_id']
});

// Track message latency
const messageLatency = new Histogram({
  name: 'websocket_message_latency_seconds',
  help: 'WebSocket message latency',
  buckets: [0.001, 0.01, 0.1, 1, 5]
});
```

## Observability Stack

### Recommended Stack

**Components**:

- **Logs**: Loki + Promtail
- **Metrics**: Prometheus + Grafana
- **Traces**: Tempo + Grafana
- **Dashboards**: Grafana
- **Alerting**: Grafana Alerting / Prometheus Alertmanager

### Alternative Stacks

**Cloud-Native**:

- AWS CloudWatch
- Azure Monitor
- Google Cloud Operations

**Commercial**:

- Datadog
- New Relic
- Dynatrace
- Splunk

**Open Source**:

- ELK Stack (Elasticsearch, Logstash, Kibana)
- Jaeger (tracing)
- Zipkin (tracing)

## Alerting

### Alert Types

**Infrastructure Alerts**:

- High CPU usage (> 80%)
- High memory usage (> 85%)
- Disk space low (< 10%)
- Service down

**Application Alerts**:

- High error rate (> 1%)
- Slow response time (p95 > 1s)
- High request rate (> threshold)
- Failed health checks

**Business Alerts**:

- Payment failures
- User registration drops
- Revenue anomalies
- SLA violations

### Alert Configuration

```yaml
# Prometheus alert rule
groups:
  - name: application
    rules:
      - alert: HighErrorRate
        expr: rate(http_requests_total{status=~"5.."}[5m]) > 0.01
        for: 5m
        labels:
          severity: critical
        annotations:
          summary: "High error rate detected"
          description: "Error rate is {{ $value }} for {{ $labels.service }}"
```

## Performance Monitoring

### Key Performance Indicators (KPIs)

**Response Time**:

- p50 (median)
- p95 (95th percentile)
- p99 (99th percentile)
- Max response time

**Throughput**:

- Requests per second
- Messages per second
- Transactions per second

**Error Rate**:

- 4xx errors (client errors)
- 5xx errors (server errors)
- Timeout errors
- Connection errors

**Availability**:

- Uptime percentage
- Mean time between failures (MTBF)
- Mean time to recovery (MTTR)

### SLIs, SLOs, and SLAs

**Service Level Indicators (SLIs)**:

- Measurable metrics (e.g., response time, error rate)

**Service Level Objectives (SLOs)**:

- Target values for SLIs (e.g., 99.9% uptime)

**Service Level Agreements (SLAs)**:

- Contractual commitments with consequences

**Example**:

```yaml
SLI: API response time p95
SLO: p95 < 500ms for 99.9% of requests
SLA: 99.9% uptime with credits for violations
```

## Debugging with Observability

### Troubleshooting Workflow

1. **Identify the Problem**
   - Check dashboards for anomalies
   - Review recent alerts
   - Check error logs

2. **Correlate Data**
   - Find correlation ID
   - View all logs for that request
   - Check related traces
   - Review metrics during incident

3. **Analyze Root Cause**
   - Follow trace spans
   - Check service dependencies
   - Review error messages
   - Analyze performance bottlenecks

4. **Verify Fix**
   - Deploy fix
   - Monitor metrics
   - Check error rates
   - Verify traces

### Common Issues

**High Latency**:

- Check database query performance
- Review external API calls
- Analyze trace spans
- Check resource utilization

**High Error Rate**:

- Review error logs
- Check service dependencies
- Verify configuration
- Check rate limits

**Memory Leaks**:

- Monitor memory metrics over time
- Check for unclosed connections
- Review object retention
- Analyze heap dumps

## Security and Compliance

### Sensitive Data

**Never Log**:

- Passwords
- API keys
- Credit card numbers
- Personal health information (PHI)
- Personally identifiable information (PII)

**Redaction**:

```typescript
// Redact sensitive fields
logger.info('User login', {
  email: redact(user.email),
  password: '[REDACTED]'
});

function redact(email: string): string {
  const [local, domain] = email.split('@');
  return `${local.substring(0, 2)}***@${domain}`;
}
```

### Audit Logging

**What to Audit**:

- Authentication attempts
- Authorization failures
- Data access
- Configuration changes
- Administrative actions

**Audit Log Format**:

```json
{
  "timestamp": "2024-11-18T10:30:00Z",
  "event": "user.login",
  "actor": "user@example.com",
  "resource": "authentication",
  "action": "login",
  "result": "success",
  "ip_address": "192.168.1.1",
  "user_agent": "Mozilla/5.0...",
  "correlation_id": "abc-123-def"
}
```

## Cost Optimization

### Log Retention

**Strategy**:

- Hot storage: 7 days (fast queries)
- Warm storage: 30 days (slower queries)
- Cold storage: 90+ days (archive)

### Sampling

**Trace Sampling**:

- Sample 100% of errors
- Sample 10% of successful requests
- Sample 100% of slow requests (> 1s)

**Metric Aggregation**:

- Use histograms instead of individual measurements
- Aggregate at source before sending
- Use appropriate bucket sizes

### Data Volume

**Reduce Volume**:

- Filter noisy logs
- Use appropriate log levels
- Aggregate metrics
- Sample traces
- Compress data

## Rust Observability Patterns

### Structured Logging in Rust

**Guide**: [logging-and-observability/rust/structured-logging.md](../../logging-and-observability/rust/structured-logging.md)

**Key Tools**:

- `tracing` crate - Structured logging and tracing
- `log` crate - Traditional logging
- `slog` - Composable structured logging

**Example**:

```rust
use tracing::{info, warn, error, span, Level};

let span = span!(Level::DEBUG, "user_creation", user_id = 42);
let _enter = span.enter();

info!("Creating user");
warn!("User email not verified");
error!("Failed to create user");
```

### Metrics Collection in Rust

**Guide**: [logging-and-observability/rust/metrics-collection.md](../../logging-and-observability/rust/metrics-collection.md)

**Key Tools**:

- `prometheus` crate - Prometheus metrics
- `metrics` crate - Metrics abstraction
- `opentelemetry` - OpenTelemetry integration

**Example**:

```rust
use prometheus::{Counter, Gauge, Histogram, Registry};

let counter = Counter::new("requests_total", "Total requests").unwrap();
let gauge = Gauge::new("active_connections", "Active connections").unwrap();
let histogram = Histogram::new("request_duration_seconds", "Request duration").unwrap();

counter.inc();
gauge.set(42.0);
histogram.observe(0.5);
```

### Distributed Tracing in Rust

**Guide**: [logging-and-observability/rust/tracing.md](../../logging-and-observability/rust/tracing.md)

**Key Tools**:

- `tracing` crate - Tracing framework
- `opentelemetry` - OpenTelemetry SDK
- `tracing-opentelemetry` - Integration

**Example**:

```rust
use tracing::{instrument, info};

#[instrument]
async fn create_user(email: &str) -> Result<User> {
    info!("Creating user with email: {}", email);
    
    let user = User::new(email)?;
    info!("User created successfully");
    
    Ok(user)
}
```

### CLI Logging in Rust

**Guide**: [logging-and-observability/rust/cli-logging.md](../../logging-and-observability/rust/cli-logging.md)

**Key Patterns**:

- Structured logging for machine parsing
- Colored output for human readability
- Verbosity levels (quiet, normal, verbose, debug)
- Progress indicators

**Example**:

```rust
use tracing_subscriber::fmt;

fn setup_logging(verbosity: u8) {
    let level = match verbosity {
        0 => "warn",
        1 => "info",
        2 => "debug",
        _ => "trace",
    };
    
    fmt()
        .with_max_level(level.parse().unwrap())
        .with_writer(std::io::stderr)
        .init();
}
```

### Debugging Workflows in Rust

**Guide**: [logging-and-observability/rust/debugging-workflows.md](../../logging-and-observability/rust/debugging-workflows.md)

**Key Tools**:

- `tokio-console` - Async runtime debugging
- `gdb` - GNU debugger
- `lldb` - LLVM debugger
- `cargo-expand` - Macro expansion

**Example**:

```bash
# Enable tokio-console
TOKIO_CONSOLE=1 cargo run

# Debug with gdb
rust-gdb ./target/debug/myapp

# Expand macros
cargo expand
```

### Performance Profiling in Rust

**Guide**: [logging-and-observability/rust/profiling.md](../../logging-and-observability/rust/profiling.md)

**Key Tools**:

- `flamegraph` - Flame graph generation
- `perf` - Linux performance profiler
- `criterion` - Benchmarking framework

**Example**:

```bash
# Generate flame graph
cargo flamegraph

# Run benchmarks
cargo bench

# Profile with perf
perf record ./target/release/myapp
perf report
```

## Related Documentation

### Workspace Steering
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md)
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md)
- **Security & Compliance**: [.kiro/steering/security-compliance.md](./security-compliance.md)
- **Rust Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md)

### Best Practices
- **Comprehensive Observability Framework**: [best-practices/observability/comprehensive-observability-framework.md](../../best-practices/observability/comprehensive-observability-framework.md)
  - OpenTelemetry integration (all languages)
  - Structured logging with Loki
  - Metrics collection with Prometheus
  - Distributed tracing with Tempo
  - Grafana dashboards
  - Tenant-aware observability
  - Language-specific implementations

### Knowledge Base
- **Real-Time Communication**: [knowledge-base/real-time-communication/README.md](../../knowledge-base/real-time-communication/README.md)
- **Rust Observability**: [knowledge-base/rust/](../../knowledge-base/rust/)
- **TypeScript Observability**: [knowledge-base/typescript/](../../knowledge-base/typescript/)
- **Python Observability**: [knowledge-base/python/](../../knowledge-base/python/)
- **Kotlin Observability**: [knowledge-base/kotlin/](../../knowledge-base/kotlin/)
- **Java Observability**: [knowledge-base/java/](../../knowledge-base/java/)
- **Go Observability**: [knowledge-base/go/](../../knowledge-base/go/)
- **Dart Observability**: [knowledge-base/dart/](../../knowledge-base/dart/)

### Workspace Specs
- **Enterprise Workspace Enhancement**: [.kiro/specs/enterprise-workspace-enhancement/requirements.md](.kiro/specs/enterprise-workspace-enhancement/requirements.md)
- **Rust CLI Guide**: [.kiro/specs/rust-cli-guide/requirements.md](.kiro/specs/rust-cli-guide/requirements.md)

## Quick Reference

| Component | Purpose | Tool | Knowledge Base |
|-----------|---------|------|----------------|
| Logging | Structured logs | Loki | [Link](../../knowledge-base/observability/loki-logging.md) |
| Metrics | Time-series data | Prometheus | [Link](../../knowledge-base/observability/prometheus-metrics.md) |
| Tracing | Distributed traces | Tempo | [Link](../../knowledge-base/observability/tempo-tracing.md) |
| Dashboards | Visualization | Grafana | [Link](../../knowledge-base/observability/grafana-dashboards.md) |
| Context | Correlation | W3C Trace Context | [Link](../../knowledge-base/observability/context-propagation.md) |
| Correlation | Request tracking | UUID | [Link](../../knowledge-base/observability/correlation-ids.md) |
