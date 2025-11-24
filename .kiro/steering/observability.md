---
inclusion: always
---

# Observability and Monitoring Steering

**Purpose**: High-level guidance for observability patterns and implementation across all workspace projects. For comprehensive details, see [Observability Guide](../../knowledge-base/observability/).

---

## Core Principles

1. **Three Pillars**: Implement logging, metrics, and tracing for complete observability. All three are required for production systems; don't skip any pillar.
2. **Structured Data**: Use structured logging (JSON) and consistent data formats. Never use unstructured text logs in production; they're unsearchable and unmachine-readable.
3. **Correlation**: Include correlation IDs (trace IDs) to trace requests across services. Propagate via W3C Trace Context headers for cross-service tracking.
4. **Actionable Alerts**: Create alerts that lead to clear actions. Avoid alert fatigue; every alert should require investigation or action.
5. **Cost Optimization**: Balance observability coverage with storage and processing costs. Sample high-volume events; retain critical events longer.

---

## Implementation Standards

### Logging

| Aspect | Standard | Implementation |
|--------|----------|-----------------|
| **Format** | Structured JSON with correlation ID | Every log entry must include `trace_id`, `span_id`, `timestamp`, `level`, `message`, `context` |
| **Levels** | DEBUG, INFO, WARN, ERROR, FATAL | Use appropriate level; never log sensitive data (passwords, tokens, PII) |
| **Correlation** | Propagate trace ID through all operations | Extract from request headers; include in all downstream calls |
| **Sampling** | Sample high-volume events (>1000/sec) | Keep 100% of ERROR and FATAL; sample INFO/DEBUG based on volume |
| **Retention** | Language/framework specific | Rust: `tracing` crate; TypeScript: `winston` or `pino`; Python: `structlog` or `python-json-logger` |

### Metrics

| Aspect | Standard | Implementation |
|--------|----------|-----------------|
| **Format** | Prometheus exposition format | Expose metrics on `/metrics` endpoint; use standard naming conventions |
| **Naming** | `namespace_subsystem_metric_unit` | Example: `app_http_requests_total`, `app_db_query_duration_seconds` |
| **Types** | Counter, Gauge, Histogram, Summary | Counter: cumulative; Gauge: current value; Histogram/Summary: distributions |
| **Cardinality** | Keep label cardinality low | Avoid high-cardinality labels (user IDs, request IDs); use trace IDs instead |
| **Scrape Interval** | 15-30 seconds default | Configure based on system needs; balance freshness with storage |

### Tracing

| Aspect | Standard | Implementation |
|--------|----------|-----------------|
| **Framework** | OpenTelemetry (OTEL) | Use OTEL SDK for language; export to Tempo or Jaeger |
| **Span Creation** | Create spans for significant operations | Database queries, external API calls, business logic boundaries |
| **Span Attributes** | Include relevant context | Operation name, status, error details, user context (non-sensitive) |
| **Sampling** | Head-based sampling for high-volume services | Sample 1-10% of traces; keep 100% of error traces |
| **Propagation** | W3C Trace Context headers | Propagate `traceparent` header across service boundaries |

---

## Decision Guide for AI Assistants

### When to Add Logging

**Always log**:
- Application startup/shutdown events
- Configuration changes
- Authentication/authorization events
- Errors and exceptions (with stack traces)
- Performance-critical operations (with duration)

**Never log**:
- Sensitive data (passwords, tokens, API keys, PII)
- High-frequency events without sampling (>1000/sec)
- Debug information in production (use DEBUG level, not INFO)
- Raw request/response bodies (log summaries instead)

### When to Add Metrics

**Always expose**:
- Request count and latency (by endpoint/operation)
- Error rate (by type)
- Resource usage (CPU, memory, disk, connections)
- Business metrics (transactions, conversions, etc.)
- Queue depths and processing times

**Don't expose**:
- Individual user/request IDs (use trace IDs instead)
- Sensitive business data (use aggregates instead)
- Metrics that change every request (use histograms instead)

### When to Create Spans

**Create spans for**:
- HTTP requests (automatic with OTEL middleware)
- Database queries
- External API calls
- Long-running operations (>100ms)
- Business logic boundaries

**Don't create spans for**:
- Every function call (too noisy; use logs instead)
- Trivial operations (<1ms)
- Operations already traced by middleware

### Language-Specific Implementation

| Language | Logging | Metrics | Tracing |
|----------|---------|---------|---------|
| **Rust** | `tracing` crate with `tracing-subscriber` | `prometheus` crate | `opentelemetry` with `tracing-opentelemetry` |
| **TypeScript** | `winston` or `pino` with JSON formatter | `prom-client` | `@opentelemetry/api` and SDK |
| **Python** | `structlog` or `python-json-logger` | `prometheus-client` | `opentelemetry-api` and SDK |
| **Java/Kotlin** | `SLF4J` with `Logback` or `Log4j2` | `micrometer` | `OpenTelemetry Java agent` |
| **Go** | `zap` or `logrus` with JSON formatter | `prometheus/client_golang` | `go.opentelemetry.io/otel` |

---

## Common Patterns

### Correlation ID Propagation

```
Request arrives with traceparent header
  ↓
Extract trace_id and span_id
  ↓
Include in all logs and metrics
  ↓
Propagate to downstream services
  ↓
Trace entire request flow across services
```

### Error Handling with Observability

- **Log errors** with full context (operation, inputs, error details)
- **Emit error metric** to track error rate
- **Mark span as error** with error details
- **Never silently swallow errors** without logging

### Performance Monitoring

- **Histogram metrics** for operation duration (p50, p95, p99)
- **Span attributes** for operation details
- **Logs** for slow operations (>threshold)
- **Alerts** for degraded performance (p95 > threshold)

---

## See Also

- **Observability Patterns**: [knowledge-base/observability/](../../knowledge-base/observability/)
- **OpenTelemetry Integration**: [knowledge-base/observability/opentelemetry-spring-boot.md](../../knowledge-base/observability/opentelemetry-spring-boot.md)
- **Real-Time Communication Observability**: [knowledge-base/real-time-communication/observability-metrics.md](../../knowledge-base/real-time-communication/observability-metrics.md)
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md)
- **Operations Guide**: [.kiro/steering/operations.md](./operations.md)

---

**For detailed guidance, examples, implementation details, and best practices, see the [Observability Guide](../../knowledge-base/observability/).**
