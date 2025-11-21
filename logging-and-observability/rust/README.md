# Rust Logging and Observability Guide

## Overview

This guide provides comprehensive guidance on implementing logging, metrics, tracing, and observability in Rust applications, with special focus on CLI tools and async systems. It covers structured logging with the tracing framework, metrics collection with Prometheus, distributed tracing with OpenTelemetry, debugging techniques, and performance profiling.

## Key Concepts

- **Structured Logging**: Event-based logging with key-value pairs for machine parsing
- **Metrics**: Quantitative measurements (counters, gauges, histograms) for monitoring
- **Tracing**: Distributed request tracking across service boundaries
- **Observability**: Ability to understand system behavior through logs, metrics, and traces
- **Profiling**: Performance analysis to identify bottlenecks
- **Debugging**: Techniques for understanding and fixing issues

## Documentation Structure

### Core Logging and Metrics

- **[Structured Logging](./structured-logging.md)** - Tracing framework, log levels, filtering
- **[Log Rotation](./log-rotation.md)** - File management and log rotation strategies
- **[Metrics Collection](./metrics-collection.md)** - Prometheus metrics and collection patterns

### Tracing and Debugging

- **[Distributed Tracing](./tracing.md)** - OpenTelemetry, context propagation, span creation
- **[Debugging Workflows](./debugging-workflows.md)** - Tokio-console, log analysis, common issues
- **[Performance Profiling](./profiling.md)** - Flamegraph, perf, DHAT, benchmarking

### Application-Specific

- **[CLI Logging](./cli-logging.md)** - CLI-specific logging patterns and best practices
- **[Observability Setup](./observability-setup.md)** - End-to-end observability configuration

## Quick Start

### Basic Structured Logging

```rust
use tracing::{info, warn, error};
use tracing_subscriber;

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    info!("Application started");
    warn!("This is a warning");
    error!("This is an error");
}
```

### Adding Metrics

```rust
use prometheus_client::metrics::counter::Counter;
use prometheus_client::registry::Registry;

let mut registry = Registry::default();
let requests = Counter::default();
registry.register("http_requests_total", "Total HTTP requests", requests.clone());

requests.inc();
```

### Distributed Tracing

```rust
use tracing::{span, Level};

let span = span!(Level::INFO, "request_handler", user_id = 42);
let _guard = span.enter();

// Code within this scope is traced
```

## Best Practices

### Logging

- Use structured logging with key-value pairs
- Include correlation IDs for request tracking
- Avoid logging sensitive data (passwords, tokens, PII)
- Use appropriate log levels (DEBUG, INFO, WARN, ERROR)
- Implement log filtering by level and target
- Use async logging for performance

### Metrics

- Choose appropriate metric types (counter, gauge, histogram)
- Use meaningful names and labels
- Avoid high cardinality labels
- Set appropriate histogram buckets
- Expose metrics on /metrics endpoint
- Monitor metrics in production

### Tracing

- Trace critical paths and important operations
- Include business context in spans
- Propagate context across service boundaries
- Sample traces appropriately
- Export to centralized backend
- Use for debugging and performance analysis

### Performance

- Profile in release mode
- Use flamegraph for CPU profiling
- Use DHAT for memory profiling
- Identify hot paths
- Measure before and after optimization
- Consider logging overhead

## Tools and Crates

### Logging

- **tracing** - Structured, event-based logging framework
- **tracing-subscriber** - Consumes and formats tracing events
- **tracing-appender** - File rotation and log management
- **log** - Lower-level logging facade

### Metrics

- **prometheus-client** - Official Prometheus client
- **metrics** - Metrics facade
- **metrics-exporter-prometheus** - Prometheus exporter

### Tracing

- **opentelemetry** - OpenTelemetry framework
- **tracing-opentelemetry** - Bridge between tracing and OpenTelemetry
- **opentelemetry-jaeger** - Jaeger exporter
- **opentelemetry-otlp** - OTLP exporter

### Debugging

- **tokio-console** - Async debugging tool
- **console-subscriber** - Console subscriber for tokio-console
- **tracing-tree** - Tree-structured tracing output

### Profiling

- **flamegraph** - Flamegraph generation
- **criterion** - Benchmarking framework
- **divan** - Benchmarking framework
- **pprof** - Profiling support

## Common Patterns

### Request Correlation

Track requests across services using correlation IDs:

```rust
let correlation_id = uuid::Uuid::new_v4();
let span = tracing::info_span!("request", %correlation_id);
let _guard = span.enter();
```

### Error Context

Provide actionable error messages:

```rust
error!(
    error = ?err,
    user_id = user_id,
    operation = "create_user",
    "Failed to create user"
);
```

### Performance Monitoring

Track operation performance:

```rust
let start = std::time::Instant::now();
let result = expensive_operation().await;
let elapsed = start.elapsed();
info!(duration_ms = elapsed.as_millis(), "Operation completed");
```

## Related Documentation

- **[Specification-Driven Development](../../.kiro/steering/specification-driven-development.md)** - Feature specification process
- **[Testing Strategies](../../.kiro/steering/testing-strategies.md)** - Testing guidance
- **[Security & Compliance](../../.kiro/steering/security-compliance.md)** - Security best practices
- **[Observability Steering](../../.kiro/steering/observability.md)** - Workspace observability guidance

## Next Steps

1. Start with [Structured Logging](./structured-logging.md) to understand the tracing framework
2. Add [Metrics Collection](./metrics-collection.md) for monitoring
3. Implement [Distributed Tracing](./tracing.md) for multi-service systems
4. Use [Debugging Workflows](./debugging-workflows.md) for troubleshooting
5. Apply [Performance Profiling](./profiling.md) for optimization
6. Follow [CLI Logging](./cli-logging.md) patterns for command-line tools

## Resources

- [Tracing Documentation](https://docs.rs/tracing)
- [Prometheus Documentation](https://prometheus.io/)
- [OpenTelemetry Documentation](https://opentelemetry.io/)
- [Rust Performance Book](https://nnethercote.github.io/perf-book/)
- [Tokio-Console](https://github.com/tokio-rs/console)

