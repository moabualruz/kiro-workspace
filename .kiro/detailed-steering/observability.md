# Observability

**Command**: Three pillars (logging, metrics, tracing). Structured data. Correlation IDs. Actionable alerts. Cost optimization.

## Standards

| Aspect | Requirement | Implementation |
|--------|-------------|----------------|
| **Logging** | Structured JSON; trace_id, level, timestamp | `tracing` crate; ERROR always, INFO 10%, DEBUG 1% |
| **Metrics** | Prometheus format; `namespace_subsystem_metric_unit` | Counters, gauges, histograms; `/metrics` endpoint |
| **Tracing** | OpenTelemetry; W3C Trace Context headers | Spans for significant operations; 100% errors, 1% success |
| **Sampling** | 100% ERROR/WARN; 10% INFO; 1% DEBUG/TRACE | Runtime configurable rates |

## Logging Rules

**Always Log**: System boundaries, errors, state changes, significant operations
**Never Log**: Secrets, API keys, passwords, PII, every function call, tight loops

## Metrics Rules

**Create For**: Performance operations, resource usage, business metrics, alerting
**Don't Create For**: Every variable, debugging (use logs/traces)

## Tracing Rules

**Trace For**: Request flow, latency analysis, complex workflows, performance profiling
**Don't Trace**: Every function, tight loops (use sampling)

## Rust Implementation

```rust
// Logging
tracing_subscriber::fmt().json().init();
info!(trace_id = %trace_id, "Operation started");

// Metrics
let duration = Histogram::new("ricecoder_request_duration_ms", "Request duration")?;
let timer = duration.start_timer();

// Tracing
let tracer = global::tracer("ricecoder");
let telemetry = OpenTelemetryLayer::new(tracer);
```

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "observability", "logging", "metrics", "tracing", "monitoring", "telemetry", "prometheus", "opentelemetry", "alerts"

**Observability Enforcement**:

- Implement structured logging with correlation IDs
- Recommend appropriate sampling rates
- Validate three pillars implementation
- Ensure cost-effective monitoring

## Conditional Loading

**Always Load**: When implementing observability, monitoring systems, debugging issues

**Load When Needed** (trigger keywords in parentheses):

- **Architecture** (system design, distributed systems): [architecture-standards.md](./architecture-standards.md) for system design
- **Operations** (deployment, production, monitoring): [operations.md](./operations.md) for deployment and monitoring
- **Quality** (testing, reliability): [quality-standards.md](./quality-standards.md) for testing observability

## Resources

**Knowledge Base**: Always follow these observability guides: learning/knowledge-base/observability/context-propagation.md, learning/knowledge-base/observability/correlation-ids.md, learning/knowledge-base/observability/grafana-dashboards.md, learning/knowledge-base/observability/loki-logging.md, learning/knowledge-base/observability/opentelemetry-flutter.md, learning/knowledge-base/observability/opentelemetry-spring-boot.md, learning/knowledge-base/observability/prometheus-metrics.md, learning/knowledge-base/observability/tempo-tracing.md, learning/knowledge-base/observability/tenant-aware-observability.md

**Operations**: Always follow these observability operations guides: learning/operations/observability/grafana-setup.md, learning/operations/observability/log-rotation-retention.md, learning/operations/observability/loki-setup.md, learning/operations/observability/otel-collector-setup.md, learning/operations/observability/prometheus-setup.md, learning/operations/observability/sentry-integration.md, learning/operations/observability/sentry-self-hosted.md, learning/operations/observability/tempo-setup.md. For CI examples, follow learning/operations/ci-examples/README.md

**Process**: [architecture-standards](./architecture-standards.md) | [operations](./operations.md) | [quality-standards](./quality-standards.md)
