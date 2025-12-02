---
inclusion: always
---

# Observability and Monitoring Steering

**Purpose**: High-level guidance for observability patterns and implementation across all workspace projects. Observability enables understanding system behavior, diagnosing issues, and optimizing performance. For comprehensive details, see [Observability Guide](../../knowledge-base/observability/).

---

## Core Principles

1. **Three Pillars**: Implement logging, metrics, and tracing for complete observability. All three are required for production systems. Logging captures events, metrics measure system state, tracing tracks request flow.
2. **Structured Data**: Use structured logging (JSON) and consistent data formats. Never use unstructured text logs in production. Structured data enables automated analysis and correlation.
3. **Correlation**: Include correlation IDs (trace IDs) to trace requests across services and components. Propagate via W3C Trace Context headers. Every log entry must include a trace ID for request tracing.
4. **Actionable Alerts**: Create alerts that lead to clear actions. Avoid alert fatigue; every alert should require investigation. Include context (service, environment, metric value) in alert messages.
5. **Cost Optimization**: Balance observability coverage with storage and processing costs. Sample high-volume events; retain critical events longer. Errors and warnings are always captured; info/debug are sampled.

---

## Implementation Standards

### Logging

- Use structured JSON format with consistent field names
- Include: timestamp, level, trace_id, span_id, service, message, context
- Never log secrets, API keys, passwords, or PII
- Log at appropriate levels: ERROR (failures), WARN (degradation), INFO (state changes), DEBUG (detailed flow)
- Use `tracing` crate in Rust; configure with `tracing-subscriber`

### Metrics

- Use Prometheus format with `namespace_subsystem_metric_unit` naming (e.g., `ricecoder_agent_duration_ms`)
- Metric types: counters (cumulative), gauges (current value), histograms (distributions)
- Include labels for dimensions: service, environment, agent_type, status
- Expose metrics on `/metrics` endpoint (HTTP) or via push gateway
- Collect: request latency, error rates, resource usage, business metrics

### Tracing

- Use OpenTelemetry (OTEL) for distributed tracing
- Propagate trace context via W3C Trace Context headers
- Create spans for significant operations: API calls, database queries, agent execution
- Include span attributes: user_id, resource_id, operation_type, status
- Sample traces: 100% for errors, configurable percentage for success

### Sampling Strategy

- **Errors/Warnings**: 100% capture; always retained
- **Info**: Sample based on volume; default 10% in production
- **Debug**: Sample based on volume; default 1% in production
- **Trace**: Sample based on volume; default 1% in production
- Allow runtime configuration of sampling rates

---

## Quick Reference

| Aspect | Standard | When to Use |
|--------|----------|------------|
| **Logging** | Structured JSON with trace_id, level, timestamp | Every operation; errors always, info/debug sampled |
| **Metrics** | Prometheus format; `namespace_subsystem_metric_unit` naming | Performance tracking, alerting, dashboards |
| **Tracing** | OpenTelemetry (OTEL); W3C Trace Context headers | Request flow tracking, latency analysis, debugging |
| **Sampling** | 100% ERROR/FATAL; 10% INFO; 1% DEBUG in production | Balance coverage with storage costs |

---

## Decision Criteria

### When to Add Logging

- ✅ At system boundaries (API entry/exit, file I/O, network calls)
- ✅ On errors and exceptions (always include error context)
- ✅ On state changes (service startup, configuration changes)
- ✅ On significant operations (agent execution, workflow completion)
- ❌ Don't log every function call (use tracing spans instead)
- ❌ Don't log in tight loops (sample or aggregate)

### When to Add Metrics

- ✅ For performance-critical operations (latency, throughput)
- ✅ For resource usage (memory, CPU, file handles)
- ✅ For business metrics (requests processed, errors, success rate)
- ✅ For alerting (error rates, latency percentiles)
- ❌ Don't create metrics for every variable
- ❌ Don't use metrics for debugging (use logs/traces instead)

### When to Add Tracing

- ✅ For request flow across services or components
- ✅ For understanding latency distribution
- ✅ For debugging complex workflows
- ✅ For performance profiling
- ❌ Don't trace every function (use sampling)
- ❌ Don't trace in tight loops

---

## Rust-Specific Implementation

### Logging Setup

```rust
use tracing::{info, warn, error, debug};
use tracing_subscriber::fmt;

// In main or initialization
tracing_subscriber::fmt()
    .with_max_level(Level::INFO)
    .with_target(true)
    .with_thread_ids(true)
    .json()  // Structured JSON output
    .init();

// Usage
info!(trace_id = %trace_id, "Operation started");
error!(error = %err, "Operation failed");
```

### Metrics Setup

```rust
use prometheus::{Counter, Histogram, Registry};

let request_duration = Histogram::new("ricecoder_request_duration_ms", "Request duration")?;
let error_count = Counter::new("ricecoder_errors_total", "Total errors")?;

// Usage
let timer = request_duration.start_timer();
// ... operation ...
timer.observe_duration();
```

### Tracing Setup

```rust
use opentelemetry::global;
use tracing_opentelemetry::OpenTelemetryLayer;

let tracer = global::tracer("ricecoder");
let telemetry = OpenTelemetryLayer::new(tracer);

tracing_subscriber::registry()
    .with(telemetry)
    .init();
```

---

## See Also

- **Observability Patterns**: [knowledge-base/observability/](../../knowledge-base/observability/) - Comprehensive patterns and examples
- **OpenTelemetry Integration**: [knowledge-base/observability/opentelemetry-spring-boot.md](../../knowledge-base/observability/opentelemetry-spring-boot.md) - Framework-specific guidance
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Architecture patterns
- **Operations Guide**: [.kiro/steering/operations.md](./operations.md) - Operational procedures
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - Testing and error handling

---

**For detailed guidance, examples, implementation details, and best practices, see the [Observability Guide](../../knowledge-base/observability/).**
