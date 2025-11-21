# Metrics Collection in Rust

## Overview

Metrics are quantitative measurements of system behavior used for monitoring and alerting. The `prometheus-client` crate provides an official Rust implementation of the Prometheus metrics format, enabling collection and export of metrics for monitoring systems like Prometheus and Grafana.

## Key Concepts

- **Counter**: Monotonically increasing value (requests, errors)
- **Gauge**: Value that can increase or decrease (temperature, memory)
- **Histogram**: Distribution of values with buckets (latency, size)
- **Summary**: Similar to histogram with quantiles
- **Labels**: Dimensions for grouping metrics
- **Registry**: Central collection of metrics

## Basic Setup

### Installation

Add dependencies to `Cargo.toml`:

```toml
[dependencies]
prometheus-client = "0.24"
tokio = { version = "1", features = ["full"] }
```

### Creating a Registry

Initialize metrics registry:

```rust
use prometheus_client::registry::Registry;

fn main() {
    let mut registry = Registry::default();

    // Register metrics with the registry
}
```

## Metric Types

### Counter

Track monotonically increasing values:

```rust
use prometheus_client::metrics::counter::Counter;
use prometheus_client::registry::Registry;

fn main() {
    let mut registry = Registry::default();

    let requests = Counter::default();
    registry.register(
        "http_requests_total",
        "Total HTTP requests",
        requests.clone(),
    ).unwrap();

    // Increment counter
    requests.inc();
    requests.inc_by(5);
}
```

### Gauge

Track values that can increase or decrease:

```rust
use prometheus_client::metrics::gauge::Gauge;
use prometheus_client::registry::Registry;

fn main() {
    let mut registry = Registry::default();

    let memory_usage = Gauge::default();
    registry.register(
        "memory_usage_bytes",
        "Memory usage in bytes",
        memory_usage.clone(),
    ).unwrap();

    // Set and modify gauge
    memory_usage.set(1024);
    memory_usage.inc_by(512);
    memory_usage.dec_by(256);
}
```

### Histogram

Track distribution of values:

```rust
use prometheus_client::metrics::histogram::Histogram;
use prometheus_client::registry::Registry;

fn main() {
    let mut registry = Registry::default();

    let request_duration = Histogram::new(
        vec![0.001, 0.01, 0.1, 1.0, 10.0]  // Buckets in seconds
    );
    registry.register(
        "request_duration_seconds",
        "Request duration in seconds",
        request_duration.clone(),
    ).unwrap();

    // Record observations
    request_duration.observe(0.05);
    request_duration.observe(0.5);
}
```

### Summary

Track quantiles of values:

```rust
use prometheus_client::metrics::histogram::Histogram;

fn main() {
    // Histogram can be used as summary
    let latency = Histogram::new(
        vec![0.001, 0.01, 0.1, 1.0]
    );

    latency.observe(0.025);
}
```

## Labels and Dimensions

### Labeled Metrics

Add dimensions to metrics:

```rust
use prometheus_client::metrics::counter::Counter;
use prometheus_client::metrics::family::Family;
use prometheus_client::registry::Registry;

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct RequestLabels {
    method: String,
    status: u16,
}

fn main() {
    let mut registry = Registry::default();

    let requests = Family::<RequestLabels, Counter>::default();
    registry.register(
        "http_requests_total",
        "Total HTTP requests",
        requests.clone(),
    ).unwrap();

    // Increment with labels
    requests.get_or_create(&RequestLabels {
        method: "GET".to_string(),
        status: 200,
    }).inc();
}
```

### Label Best Practices

Avoid high cardinality labels:

```rust
// ❌ Wrong - unbounded cardinality
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct BadLabels {
    user_id: u64,  // Unbounded!
}

// ✅ Correct - bounded cardinality
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct GoodLabels {
    method: String,      // Limited values
    status: u16,         // Limited values
    endpoint: String,    // Limited values
}
```

## Exposing Metrics

### HTTP Endpoint

Expose metrics on /metrics endpoint:

```rust
use prometheus_client::encoding::text::encode;
use prometheus_client::registry::Registry;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    let registry = Arc::new(Registry::default());

    // Create HTTP server
    let app = axum::Router::new()
        .route("/metrics", axum::routing::get(metrics_handler));

    async fn metrics_handler(
        axum::extract::State(registry): axum::extract::State<Arc<Registry>>,
    ) -> String {
        let mut buffer = vec![];
        encode(&mut buffer, &registry).unwrap();
        String::from_utf8(buffer).unwrap()
    }

    // Start server
}
```

### Text Format

Metrics are exposed in Prometheus text format:

```
# HELP http_requests_total Total HTTP requests
# TYPE http_requests_total counter
http_requests_total{method="GET",status="200"} 1234
http_requests_total{method="POST",status="201"} 567
```

## Common Patterns

### Request Counting

Count HTTP requests:

```rust
use prometheus_client::metrics::counter::Counter;
use prometheus_client::metrics::family::Family;

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct HttpLabels {
    method: String,
    status: u16,
}

async fn handle_request(
    method: String,
    status: u16,
    requests: Family<HttpLabels, Counter>,
) {
    requests.get_or_create(&HttpLabels { method, status }).inc();
}
```

### Latency Tracking

Track request latency:

```rust
use prometheus_client::metrics::histogram::Histogram;
use std::time::Instant;

async fn handle_request(latency: Histogram) {
    let start = Instant::now();

    // Process request

    let elapsed = start.elapsed().as_secs_f64();
    latency.observe(elapsed);
}
```

### Resource Monitoring

Monitor system resources:

```rust
use prometheus_client::metrics::gauge::Gauge;

fn update_memory_metrics(memory_gauge: Gauge) {
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            if line.starts_with("VmRSS:") {
                if let Ok(kb) = line.split_whitespace().nth(1).unwrap_or("0").parse::<u64>() {
                    memory_gauge.set(kb * 1024);
                }
            }
        }
    }
}
```

## Advanced Patterns

### Metric Families

Group related metrics:

```rust
use prometheus_client::metrics::counter::Counter;
use prometheus_client::metrics::family::Family;

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct ApiLabels {
    endpoint: String,
    method: String,
}

fn create_api_metrics() -> Family<ApiLabels, Counter> {
    Family::default()
}
```

### Atomic Operations

Use atomic operations for thread-safe metrics:

```rust
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

fn create_atomic_counter() -> Arc<AtomicU64> {
    Arc::new(AtomicU64::new(0))
}

fn increment_counter(counter: &Arc<AtomicU64>) {
    counter.fetch_add(1, Ordering::Relaxed);
}
```

### Middleware Integration

Integrate metrics with web framework:

```rust
use axum::middleware::Next;
use axum::http::Request;
use prometheus_client::metrics::counter::Counter;

async fn metrics_middleware<B>(
    req: Request<B>,
    next: Next,
) -> axum::response::Response {
    let method = req.method().to_string();
    let path = req.uri().path().to_string();

    let response = next.run(req).await;

    let status = response.status().as_u16();

    // Record metrics
    println!("Method: {}, Path: {}, Status: {}", method, path, status);

    response
}
```

## Best Practices

### Naming Conventions

Follow Prometheus naming conventions:

```rust
// ✅ Correct - descriptive, unit suffix
"http_request_duration_seconds"
"memory_usage_bytes"
"database_connections_total"

// ❌ Wrong - vague, no units
"request_time"
"memory"
"connections"
```

### Label Cardinality

Keep label cardinality bounded:

```rust
// ✅ Correct - limited values
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct Labels {
    status: u16,      // ~10 values
    method: String,   // ~5 values
}

// ❌ Wrong - unbounded
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct BadLabels {
    request_id: String,  // Millions of values!
}
```

### Histogram Buckets

Choose appropriate buckets:

```rust
// ✅ Correct - reasonable buckets for latency
vec![0.001, 0.01, 0.1, 1.0, 10.0]  // 1ms to 10s

// ❌ Wrong - too many or too few
vec![0.0, 1000.0]  // Only 2 buckets
```

### Metric Lifecycle

Clean up metrics properly:

```rust
fn cleanup_metrics(registry: &mut Registry) {
    // Unregister metrics when no longer needed
    // (Implementation depends on registry)
}
```

## Troubleshooting

### Metrics Not Appearing

Ensure metrics are registered:

```rust
// ✅ Correct
registry.register("metric_name", "description", metric).unwrap();

// ❌ Wrong - not registered
let metric = Counter::default();
metric.inc();  // Won't appear in output
```

### High Cardinality Issues

Monitor label cardinality:

```rust
fn check_metric_cardinality(registry: &Registry) {
    // Count unique label combinations
    // Alert if cardinality is too high
}
```

### Performance Impact

Use efficient metric types:

```rust
// ✅ Efficient - counter for monotonic values
let counter = Counter::default();

// ❌ Inefficient - gauge for monotonic values
let gauge = Gauge::default();
```

## Related Topics

- **[Structured Logging](./structured-logging.md)** - Logging framework
- **[Distributed Tracing](./tracing.md)** - Request tracing
- **[Observability Setup](./observability-setup.md)** - Complete setup

## Resources

- [Prometheus-Client Documentation](https://docs.rs/prometheus-client)
- [Prometheus Documentation](https://prometheus.io/)
- [Prometheus Best Practices](https://prometheus.io/docs/practices/naming/)

