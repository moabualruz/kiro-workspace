# Structured Logging in Rust

## Overview

Structured logging is the practice of logging with key-value pairs instead of unstructured text messages. This enables machine parsing, filtering, and analysis of logs. The Rust ecosystem provides the `tracing` framework for structured, event-based logging that integrates seamlessly with async/await and the Tokio runtime.

## Key Concepts

### Tracing Framework

The `tracing` crate provides:

- **Spans**: Hierarchical contexts representing operations or scopes
- **Events**: Discrete log messages with associated data
- **Subscribers**: Consume and process tracing data
- **Layers**: Composable filtering and formatting

### Log Levels

Standard log levels from most to least severe:

- **ERROR**: Errors that require immediate attention
- **WARN**: Warnings about potentially problematic situations
- **INFO**: General informational messages
- **DEBUG**: Detailed debugging information
- **TRACE**: Very detailed tracing information

## Basic Setup

### Installation

Add dependencies to `Cargo.toml`:

```toml
[dependencies]
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["fmt", "env-filter"] }
tokio = { version = "1", features = ["full"] }
```

### Initialization

Initialize tracing in your application:

```rust
use tracing_subscriber;

#[tokio::main]
async fn main() {
    // Initialize with default formatting
    tracing_subscriber::fmt::init();

    // Your application code
}
```

### Basic Logging

Log events at different levels:

```rust
use tracing::{debug, info, warn, error};

fn process_request(user_id: u64) {
    debug!("Processing request");
    info!(user_id = user_id, "User request received");
    warn!("Unusual activity detected");
    error!("Failed to process request");
}
```

## Structured Fields

### Adding Context

Include key-value pairs in log messages:

```rust
use tracing::info;

fn create_user(name: &str, email: &str) {
    info!(
        name = name,
        email = email,
        "Creating new user"
    );
}
```

### Field Types

Supported field types:

```rust
use tracing::info;

fn log_various_types() {
    let count: u32 = 42;
    let ratio: f64 = 3.14;
    let active: bool = true;
    let data: &[u8] = b"bytes";

    info!(
        count = count,
        ratio = ratio,
        active = active,
        data = ?data,  // Debug format
        "Various field types"
    );
}
```

### Display vs Debug

Use `?` for Debug formatting, no prefix for Display:

```rust
use tracing::info;

struct User {
    id: u64,
    name: String,
}

impl std::fmt::Display for User {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "User({})", self.name)
    }
}

fn log_user(user: &User) {
    info!(user = %user, "Display format");
    info!(user = ?user, "Debug format");
}
```

## Spans

### Creating Spans

Spans represent scopes or operations:

```rust
use tracing::{span, Level, info};

fn handle_request(request_id: u64) {
    let span = span!(Level::INFO, "request", request_id = request_id);
    let _guard = span.enter();

    info!("Processing request");
    // All logs within this scope are associated with the span
}
```

### Span Macros

Convenient macros for common patterns:

```rust
use tracing::{info_span, debug_span, warn_span};

fn process_data() {
    let span = info_span!("data_processing", batch_size = 100);
    let _guard = span.enter();

    info!("Starting processing");
}
```

### Nested Spans

Create hierarchical spans:

```rust
use tracing::{info_span, info};

async fn handle_request(request_id: u64) {
    let request_span = info_span!("request", request_id = request_id);
    let _request_guard = request_span.enter();

    info!("Request started");

    let db_span = info_span!("database_query");
    let _db_guard = db_span.enter();

    info!("Querying database");
    // Nested span
}
```

## Filtering

### Environment Variable Filtering

Control logging with `RUST_LOG` environment variable:

```bash
# Log everything at INFO level
RUST_LOG=info cargo run

# Log specific modules
RUST_LOG=my_app::db=debug,my_app::api=info cargo run

# Log everything at DEBUG except noisy modules
RUST_LOG=debug,my_app::noisy=info cargo run
```

### Programmatic Filtering

Configure filtering in code:

```rust
use tracing_subscriber::filter::EnvFilter;

fn main() {
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .init();
}
```

## Output Formatting

### JSON Output

Format logs as JSON for machine parsing:

```rust
use tracing_subscriber::fmt;

fn main() {
    fmt()
        .json()
        .init();
}
```

### Custom Formatting

Customize log output:

```rust
use tracing_subscriber::fmt;

fn main() {
    fmt()
        .with_target(true)
        .with_level(true)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true)
        .init();
}
```

### Compact Format

Minimal output format:

```rust
use tracing_subscriber::fmt;

fn main() {
    fmt()
        .compact()
        .init();
}
```

## Async Logging

### Async Subscriber

Use async logging for better performance:

```rust
use tracing_subscriber::fmt;

#[tokio::main]
async fn main() {
    fmt()
        .with_writer(std::io::stderr)
        .init();

    // Logging is async-aware
}
```

### Non-Blocking Writer

Prevent logging from blocking:

```rust
use tracing_subscriber::fmt;
use std::io;

fn main() {
    let (non_blocking, _guard) = tracing_appender::non_blocking(io::stderr());

    fmt()
        .with_writer(non_blocking)
        .init();
}
```

## Correlation IDs

### Request Tracking

Track requests across operations:

```rust
use tracing::{info_span, info};
use uuid::Uuid;

async fn handle_request() {
    let correlation_id = Uuid::new_v4();
    let span = info_span!("request", %correlation_id);
    let _guard = span.enter();

    info!("Request started");
    process_request().await;
    info!("Request completed");
}

async fn process_request() {
    info!("Processing");
}
```

### Extracting from Headers

Extract correlation ID from HTTP headers:

```rust
use tracing::info_span;

fn extract_correlation_id(headers: &http::HeaderMap) -> String {
    headers
        .get("x-correlation-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_else(|| &uuid::Uuid::new_v4().to_string())
        .to_string()
}

fn handle_http_request(headers: &http::HeaderMap) {
    let correlation_id = extract_correlation_id(headers);
    let span = info_span!("http_request", %correlation_id);
    let _guard = span.enter();

    // Handle request
}
```

## Best Practices

### Avoid Sensitive Data

Never log passwords, tokens, or PII:

```rust
use tracing::info;

// ❌ Wrong - logs sensitive data
fn login_user(username: &str, password: &str) {
    info!(username = username, password = password, "User login");
}

// ✅ Correct - only logs username
fn login_user(username: &str, password: &str) {
    info!(username = username, "User login");
}
```

### Use Appropriate Levels

Choose the right log level:

```rust
use tracing::{debug, info, warn, error};

fn process_data(data: &[u8]) {
    debug!("Processing {} bytes", data.len());  // Detailed info
    info!("Data processing started");             // General info
    warn!("Data size is larger than expected");   // Potential issue
    error!("Failed to process data");             // Error condition
}
```

### Include Context

Provide enough context for debugging:

```rust
use tracing::error;

fn handle_error(err: &dyn std::error::Error, user_id: u64, operation: &str) {
    error!(
        error = %err,
        user_id = user_id,
        operation = operation,
        "Operation failed"
    );
}
```

### Use Spans for Operations

Wrap operations in spans:

```rust
use tracing::info_span;

async fn fetch_user(user_id: u64) {
    let span = info_span!("fetch_user", user_id = user_id);
    let _guard = span.enter();

    // All logs here are associated with this span
}
```

## Common Patterns

### Error Handling

Log errors with context:

```rust
use tracing::error;

async fn risky_operation() -> Result<(), Box<dyn std::error::Error>> {
    match some_operation().await {
        Ok(result) => Ok(result),
        Err(err) => {
            error!(
                error = %err,
                error_debug = ?err,
                "Operation failed"
            );
            Err(err)
        }
    }
}
```

### Performance Tracking

Track operation duration:

```rust
use tracing::info;
use std::time::Instant;

async fn slow_operation() {
    let start = Instant::now();
    let result = expensive_work().await;
    let elapsed = start.elapsed();

    info!(
        duration_ms = elapsed.as_millis(),
        "Operation completed"
    );
}
```

### Conditional Logging

Log based on conditions:

```rust
use tracing::{debug, warn};

fn process_request(size: usize) {
    debug!("Processing request");

    if size > 1_000_000 {
        warn!(size = size, "Large request detected");
    }
}
```

## Troubleshooting

### Logs Not Appearing

Ensure tracing is initialized:

```rust
// Must be called once at startup
tracing_subscriber::fmt::init();
```

### Performance Issues

Use non-blocking writers:

```rust
use tracing_subscriber::fmt;

fn main() {
    let (non_blocking, _guard) = tracing_appender::non_blocking(std::io::stderr());

    fmt()
        .with_writer(non_blocking)
        .init();
}
```

### Too Much Output

Use filtering:

```bash
RUST_LOG=my_app=info cargo run
```

## Related Topics

- **[Log Rotation](./log-rotation.md)** - Managing log files
- **[Distributed Tracing](./tracing.md)** - Multi-service tracing
- **[Debugging Workflows](./debugging-workflows.md)** - Debugging techniques
- **[CLI Logging](./cli-logging.md)** - CLI-specific patterns

## Resources

- [Tracing Documentation](https://docs.rs/tracing)
- [Tracing-Subscriber Documentation](https://docs.rs/tracing-subscriber)
- [Tokio Tutorial on Tracing](https://tokio.rs/tokio/tutorial/tracing)

