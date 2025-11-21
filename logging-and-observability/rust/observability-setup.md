# End-to-End Observability Setup

## Overview

This guide provides complete, production-ready observability setup combining structured logging, metrics, and distributed tracing. It covers configuration, integration, and best practices for comprehensive system monitoring.

## Architecture

A complete observability stack includes:

```
┌─────────────────────────────────────────────────────┐
│                  Application                        │
│  ┌──────────────┬──────────────┬──────────────┐    │
│  │   Logging    │   Metrics    │   Tracing    │    │
│  └──────────────┴──────────────┴──────────────┘    │
└─────────────────────────────────────────────────────┘
         │                │                │
         ▼                ▼                ▼
    ┌─────────┐    ┌──────────┐    ┌──────────┐
    │  Loki   │    │Prometheus│    │  Jaeger  │
    └─────────┘    └──────────┘    └──────────┘
         │                │                │
         └────────────────┼────────────────┘
                          ▼
                    ┌──────────────┐
                    │   Grafana    │
                    └──────────────┘
```

## Complete Setup Example

### Dependencies

Add to `Cargo.toml`:

```toml
[dependencies]
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["fmt", "env-filter", "json"] }
tracing-appender = "0.2"
tracing-opentelemetry = "0.24"
opentelemetry = { version = "0.24", features = ["trace"] }
opentelemetry-jaeger = { version = "0.24", features = ["rt-tokio"] }
prometheus-client = "0.24"
tokio = { version = "1", features = ["full"] }
axum = "0.7"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

### Application Setup

Complete application with observability:

```rust
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::fmt;
use tracing_appender::rolling;
use prometheus_client::registry::Registry;
use prometheus_client::metrics::counter::Counter;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    // Initialize observability
    let (registry, tracer) = setup_observability().await;

    // Create application state
    let app_state = AppState {
        registry: Arc::new(registry),
    };

    // Create HTTP server
    let app = axum::Router::new()
        .route("/health", axum::routing::get(health_handler))
        .route("/metrics", axum::routing::get(metrics_handler))
        .with_state(app_state);

    // Start server
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();
}

struct AppState {
    registry: Arc<Registry>,
}

async fn setup_observability() -> (Registry, opentelemetry::sdk::trace::Tracer) {
    // Setup logging
    let file_appender = rolling::daily("./logs", "app.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    let fmt_layer = fmt::layer()
        .json()
        .with_writer(non_blocking);

    // Setup tracing
    let tracer = opentelemetry_jaeger::new_agent_pipeline()
        .with_service_name("my-service")
        .install_simple()
        .expect("Failed to install tracer");

    let telemetry_layer = tracing_opentelemetry::layer()
        .with_tracer(tracer.clone());

    // Setup metrics
    let mut registry = Registry::default();
    let requests = Counter::default();
    registry.register(
        "http_requests_total",
        "Total HTTP requests",
        requests.clone(),
    ).unwrap();

    // Initialize subscriber
    tracing_subscriber::registry()
        .with(fmt_layer)
        .with(telemetry_layer)
        .init();

    (registry, tracer)
}

async fn health_handler() -> &'static str {
    "OK"
}

async fn metrics_handler(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> String {
    let mut buffer = vec![];
    prometheus_client::encoding::text::encode(&mut buffer, &state.registry)
        .unwrap();
    String::from_utf8(buffer).unwrap()
}
```

## Configuration

### Environment Variables

Configure observability via environment:

```bash
# Logging
export RUST_LOG=info
export LOG_DIR=./logs

# Tracing
export JAEGER_AGENT_HOST=localhost
export JAEGER_AGENT_PORT=6831

# Metrics
export METRICS_PORT=9090
```

### Configuration File

Load from configuration file:

```toml
# observability.toml
[logging]
level = "info"
format = "json"
directory = "./logs"
rotation = "daily"

[tracing]
enabled = true
jaeger_host = "localhost"
jaeger_port = 6831
sample_rate = 0.1

[metrics]
enabled = true
port = 9090
```

### Loading Configuration

```rust
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct ObservabilityConfig {
    logging: LoggingConfig,
    tracing: TracingConfig,
    metrics: MetricsConfig,
}

#[derive(Serialize, Deserialize)]
struct LoggingConfig {
    level: String,
    format: String,
    directory: String,
    rotation: String,
}

#[derive(Serialize, Deserialize)]
struct TracingConfig {
    enabled: bool,
    jaeger_host: String,
    jaeger_port: u16,
    sample_rate: f64,
}

#[derive(Serialize, Deserialize)]
struct MetricsConfig {
    enabled: bool,
    port: u16,
}

fn load_config(path: &str) -> Result<ObservabilityConfig, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(path)?;
    let config = toml::from_str(&content)?;
    Ok(config)
}
```

## Integration Patterns

### Middleware Integration

Add observability middleware:

```rust
use axum::middleware::Next;
use axum::http::Request;
use tracing::info_span;
use std::time::Instant;

async fn observability_middleware<B>(
    req: Request<B>,
    next: Next,
) -> axum::response::Response {
    let method = req.method().to_string();
    let path = req.uri().path().to_string();

    let span = info_span!(
        "http_request",
        method = %method,
        path = %path,
    );

    let _guard = span.enter();

    let start = Instant::now();
    let response = next.run(req).await;
    let elapsed = start.elapsed();

    info!(
        status = response.status().as_u16(),
        duration_ms = elapsed.as_millis(),
        "Request completed"
    );

    response
}
```

### Error Handling

Integrate error handling with observability:

```rust
use tracing::error;

async fn handle_error(err: Box<dyn std::error::Error>) -> axum::response::Response {
    error!(
        error = %err,
        "Request failed"
    );

    axum::response::IntoResponse::into_response(
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error")
    )
}
```

## Monitoring and Alerting

### Key Metrics to Monitor

Essential metrics for production:

```rust
// Request metrics
- http_requests_total (counter)
- http_request_duration_seconds (histogram)
- http_requests_in_flight (gauge)

// Error metrics
- http_errors_total (counter)
- application_errors_total (counter)

// Resource metrics
- memory_usage_bytes (gauge)
- cpu_usage_percent (gauge)
- goroutines (gauge)
```

### Alert Rules

Example Prometheus alert rules:

```yaml
groups:
  - name: application
    rules:
      - alert: HighErrorRate
        expr: rate(http_errors_total[5m]) > 0.01
        for: 5m
        annotations:
          summary: "High error rate detected"

      - alert: HighLatency
        expr: histogram_quantile(0.95, http_request_duration_seconds) > 1
        for: 5m
        annotations:
          summary: "High request latency detected"

      - alert: HighMemoryUsage
        expr: memory_usage_bytes > 1000000000
        for: 5m
        annotations:
          summary: "High memory usage detected"
```

## Dashboards

### Grafana Dashboard

Create monitoring dashboard:

```json
{
  "dashboard": {
    "title": "Application Observability",
    "panels": [
      {
        "title": "Request Rate",
        "targets": [
          {
            "expr": "rate(http_requests_total[5m])"
          }
        ]
      },
      {
        "title": "Error Rate",
        "targets": [
          {
            "expr": "rate(http_errors_total[5m])"
          }
        ]
      },
      {
        "title": "Request Latency (p95)",
        "targets": [
          {
            "expr": "histogram_quantile(0.95, http_request_duration_seconds)"
          }
        ]
      }
    ]
  }
}
```

## Best Practices

### Sampling Strategy

Implement appropriate sampling:

```rust
// Development: sample all
// Staging: sample 10%
// Production: sample 1%

let sample_rate = match env::var("ENVIRONMENT").as_deref() {
    Ok("production") => 0.01,
    Ok("staging") => 0.1,
    _ => 1.0,
};

let sampler = opentelemetry::sdk::trace::Sampler::TraceIdRatioBased(sample_rate);
```

### Retention Policies

Manage data retention:

```rust
// Logs: 30 days
// Metrics: 15 days
// Traces: 7 days

fn cleanup_old_data() {
    cleanup_logs("./logs", 30);
    // Prometheus and Jaeger handle retention automatically
}
```

### Performance Considerations

Minimize observability overhead:

```rust
// Use non-blocking writers
let (non_blocking, _guard) = tracing_appender::non_blocking(file);

// Sample traces appropriately
let sampler = Sampler::TraceIdRatioBased(0.01);

// Batch metrics
// (Handled by prometheus-client)
```

## Troubleshooting

### Logs Not Appearing

Check initialization:

```rust
// Ensure subscriber is initialized
tracing_subscriber::registry()
    .with(fmt_layer)
    .init();
```

### Metrics Not Exported

Verify endpoint:

```bash
# Check metrics endpoint
curl http://localhost:9090/metrics
```

### Traces Not Appearing

Verify Jaeger connection:

```bash
# Check Jaeger is running
curl http://localhost:6831/

# Check tracer initialization
// Ensure tracer is created and used
```

## Complete Example

See [../../../projects/rust-cli-tool-demo/](../../../projects/rust-cli-tool-demo/) for a complete working example with observability.

## Related Topics

- **[Structured Logging](./structured-logging.md)** - Logging framework
- **[Metrics Collection](./metrics-collection.md)** - Metrics
- **[Distributed Tracing](./tracing.md)** - Request tracing
- **[Debugging Workflows](./debugging-workflows.md)** - Debugging
- **[Performance Profiling](./profiling.md)** - Profiling

## Resources

- [Tracing Documentation](https://docs.rs/tracing)
- [Prometheus Documentation](https://prometheus.io/)
- [OpenTelemetry Documentation](https://opentelemetry.io/)
- [Grafana Documentation](https://grafana.com/docs/)
- [Jaeger Documentation](https://www.jaegertracing.io/)

