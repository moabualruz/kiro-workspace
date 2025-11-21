# Distributed Tracing in Rust

## Overview

Distributed tracing enables tracking requests across multiple services and components. OpenTelemetry provides a standardized framework for collecting traces, metrics, and logs. The `tracing-opentelemetry` crate bridges Rust's tracing framework with OpenTelemetry for comprehensive observability.

## Key Concepts

- **Trace**: Complete request path through system
- **Span**: Individual operation within a trace
- **Context Propagation**: Passing trace context between services
- **Exporter**: Sends traces to backend (Jaeger, Tempo, Zipkin)
- **Sampler**: Decides which traces to collect
- **Baggage**: Metadata propagated with trace

## Basic Setup

### Installation

Add dependencies to `Cargo.toml`:

```toml
[dependencies]
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
tracing-opentelemetry = "0.24"
opentelemetry = { version = "0.24", features = ["trace"] }
opentelemetry-jaeger = { version = "0.24", features = ["rt-tokio"] }
```

### Initialization

Initialize OpenTelemetry:

```rust
use tracing_subscriber::layer::SubscriberExt;
use opentelemetry_jaeger::new_agent_pipeline;

#[tokio::main]
async fn main() {
    let tracer = new_agent_pipeline()
        .install_simple()
        .expect("Failed to install tracer");

    let telemetry = tracing_opentelemetry::layer().with_tracer(tracer);

    tracing_subscriber::registry()
        .with(telemetry)
        .init();
}
```

## Creating Spans

### Basic Spans

Create spans for operations:

```rust
use tracing::{span, Level};

fn process_request(request_id: u64) {
    let span = span!(Level::INFO, "process_request", request_id = request_id);
    let _guard = span.enter();

    // All operations here are traced
}
```

### Async Spans

Trace async operations:

```rust
use tracing::info_span;

async fn fetch_user(user_id: u64) {
    let span = info_span!("fetch_user", user_id = user_id);

    async {
        // Async work
    }
    .instrument(span)
    .await
}
```

### Nested Spans

Create hierarchical spans:

```rust
use tracing::info_span;

async fn handle_request(request_id: u64) {
    let request_span = info_span!("request", request_id = request_id);
    let _request_guard = request_span.enter();

    let db_span = info_span!("database");
    let _db_guard = db_span.enter();

    // Database operation
}
```

## Context Propagation

### W3C Trace Context

Propagate trace context across services:

```rust
use opentelemetry::global;
use opentelemetry::trace::Tracer;

fn inject_trace_context(headers: &mut http::HeaderMap) {
    let tracer = global::tracer("my-service");
    let span = tracer.start("http_request");

    // Inject context into headers
    opentelemetry::global::get_text_map_propagator(|propagator| {
        propagator.inject_context(
            &opentelemetry::Context::current_with_span(span),
            &mut HeaderInjector(headers),
        )
    });
}

struct HeaderInjector<'a>(&'a mut http::HeaderMap);

impl opentelemetry::propagation::Injector for HeaderInjector<'_> {
    fn set(&mut self, key: &str, value: String) {
        self.0.insert(
            http::HeaderName::from_bytes(key.as_bytes()).unwrap(),
            http::HeaderValue::from_str(&value).unwrap(),
        );
    }
}
```

### Extracting Context

Extract trace context from headers:

```rust
use opentelemetry::propagation::Extractor;

fn extract_trace_context(headers: &http::HeaderMap) {
    let extractor = HeaderExtractor(headers);

    let parent_context = opentelemetry::global::get_text_map_propagator(|propagator| {
        propagator.extract(&extractor)
    });

    // Use parent context for new spans
}

struct HeaderExtractor<'a>(&'a http::HeaderMap);

impl Extractor for HeaderExtractor<'_> {
    fn get(&self, key: &str) -> Option<&str> {
        self.0
            .get(key)
            .and_then(|v| v.to_str().ok())
    }

    fn keys(&self) -> Vec<&str> {
        self.0.keys().map(|k| k.as_str()).collect()
    }
}
```

## Exporters

### Jaeger Exporter

Export traces to Jaeger:

```rust
use opentelemetry_jaeger::new_agent_pipeline;

#[tokio::main]
async fn main() {
    let tracer = new_agent_pipeline()
        .with_service_name("my-service")
        .install_simple()
        .expect("Failed to install tracer");

    // Use tracer
}
```

### OTLP Exporter

Export via OpenTelemetry Protocol:

```rust
use opentelemetry_otlp::new_pipeline;

#[tokio::main]
async fn main() {
    let tracer = new_pipeline()
        .install_simple()
        .expect("Failed to install tracer");

    // Use tracer
}
```

### Stdout Exporter

Export to stdout for debugging:

```rust
use opentelemetry::sdk::trace::TracerProvider;
use opentelemetry::sdk::trace::SimpleSpanProcessor;
use opentelemetry::trace::TracerProvider as _;

fn setup_stdout_tracing() {
    let provider = TracerProvider::default();
    provider.add_span_processor(SimpleSpanProcessor::new(
        opentelemetry::sdk::trace::SpanExporter::default(),
    ));

    let _ = opentelemetry::global::set_tracer_provider(provider);
}
```

## Sampling

### Always Sample

Sample all traces:

```rust
use opentelemetry::sdk::trace::Sampler;

fn create_always_sampler() -> Sampler {
    Sampler::AlwaysOn
}
```

### Probabilistic Sampling

Sample a percentage of traces:

```rust
use opentelemetry::sdk::trace::Sampler;

fn create_probabilistic_sampler(ratio: f64) -> Sampler {
    Sampler::TraceIdRatioBased(ratio)
}
```

### Custom Sampling

Implement custom sampling logic:

```rust
use opentelemetry::sdk::trace::{Sampler, SamplingResult};
use opentelemetry::trace::SpanKind;

struct CustomSampler;

impl Sampler for CustomSampler {
    fn should_sample(
        &self,
        _parent_context: Option<&opentelemetry::Context>,
        _trace_id: opentelemetry::trace::TraceId,
        _name: &str,
        _span_kind: &SpanKind,
        _attributes: &opentelemetry::common::KeyValueIterable,
    ) -> SamplingResult {
        // Custom logic
        SamplingResult::RecordAndSample(vec![])
    }

    fn description(&self) -> &'static str {
        "CustomSampler"
    }
}
```

## Baggage

### Setting Baggage

Add metadata to trace:

```rust
use opentelemetry::baggage::BaggageExt;
use opentelemetry::Context;

fn set_baggage(user_id: u64) {
    let ctx = Context::current();
    let ctx = ctx.with_baggage(vec![
        ("user_id".to_string(), user_id.to_string()),
    ]);

    let _guard = ctx.attach();
}
```

### Reading Baggage

Access baggage in spans:

```rust
use opentelemetry::baggage::BaggageExt;
use opentelemetry::Context;

fn get_user_id() -> Option<String> {
    let ctx = Context::current();
    ctx.baggage()
        .get("user_id")
        .map(|v| v.to_string())
}
```

## Integration with Web Frameworks

### Axum Integration

Trace HTTP requests with Axum:

```rust
use axum::middleware::Next;
use axum::http::Request;
use tracing::info_span;

async fn tracing_middleware<B>(
    req: Request<B>,
    next: Next,
) -> axum::response::Response {
    let span = info_span!(
        "http_request",
        method = %req.method(),
        path = %req.uri().path(),
    );

    let _guard = span.enter();
    next.run(req).await
}
```

### Actix Integration

Trace HTTP requests with Actix:

```rust
use actix_web::middleware::Logger;
use tracing_actix_web::TracingLogger;

#[actix_web::main]
async fn main() {
    let app = actix_web::App::new()
        .wrap(TracingLogger::default());

    // Start server
}
```

## Best Practices

### Span Naming

Use descriptive span names:

```rust
// ✅ Correct - descriptive
let span = info_span!("database_query", table = "users");

// ❌ Wrong - vague
let span = info_span!("operation");
```

### Attribute Selection

Include relevant attributes:

```rust
// ✅ Correct - bounded attributes
let span = info_span!(
    "request",
    method = %method,
    status = status,
    user_id = user_id,
);

// ❌ Wrong - unbounded attributes
let span = info_span!(
    "request",
    request_body = %body,  // Too large!
);
```

### Sampling Strategy

Choose appropriate sampling:

```rust
// Development: sample all
// Production: sample 1% or less
let sampler = if cfg!(debug_assertions) {
    Sampler::AlwaysOn
} else {
    Sampler::TraceIdRatioBased(0.01)
};
```

### Error Handling

Record errors in spans:

```rust
use tracing::error;

async fn risky_operation() -> Result<(), Box<dyn std::error::Error>> {
    match operation().await {
        Ok(result) => Ok(result),
        Err(err) => {
            error!(error = %err, "Operation failed");
            Err(err)
        }
    }
}
```

## Troubleshooting

### Traces Not Appearing

Ensure exporter is configured:

```rust
// ✅ Correct - exporter configured
let tracer = new_agent_pipeline()
    .install_simple()
    .expect("Failed to install tracer");

// ❌ Wrong - no exporter
let tracer = opentelemetry::global::tracer("service");
```

### Missing Context

Ensure context is propagated:

```rust
// ✅ Correct - context propagated
let parent_context = extract_trace_context(headers);
let span = tracer.start_with_context("operation", &parent_context);

// ❌ Wrong - context lost
let span = tracer.start("operation");
```

### Performance Issues

Use appropriate sampling:

```rust
// ✅ Correct - sample in production
let sampler = Sampler::TraceIdRatioBased(0.01);

// ❌ Wrong - sample everything
let sampler = Sampler::AlwaysOn;
```

## Related Topics

- **[Structured Logging](./structured-logging.md)** - Logging framework
- **[Metrics Collection](./metrics-collection.md)** - Metrics
- **[Observability Setup](./observability-setup.md)** - Complete setup

## Resources

- [OpenTelemetry Documentation](https://opentelemetry.io/)
- [Tracing-OpenTelemetry Documentation](https://docs.rs/tracing-opentelemetry)
- [Jaeger Documentation](https://www.jaegertracing.io/)

