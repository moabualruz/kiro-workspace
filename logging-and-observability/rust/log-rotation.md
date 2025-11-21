# Log Rotation and File Management

## Overview

Log rotation is the practice of managing log files by rotating them based on size, time, or other criteria. This prevents log files from consuming excessive disk space and makes log analysis more manageable. The `tracing-appender` crate provides tools for implementing log rotation in Rust applications.

## Key Concepts

- **Log Rotation**: Archiving old logs and starting new ones
- **Retention Policy**: How long to keep logs
- **File Naming**: Consistent naming for rotated logs
- **Compression**: Reducing disk space with compression
- **Cleanup**: Removing old logs automatically

## Basic File Logging

### Writing to Files

Log to files instead of stdout:

```rust
use tracing_subscriber::fmt;
use std::fs::File;

fn main() {
    let file = File::create("app.log").expect("Failed to create log file");

    fmt()
        .with_writer(file)
        .init();
}
```

### Non-Blocking File Writing

Prevent logging from blocking:

```rust
use tracing_subscriber::fmt;

fn main() {
    let file = std::fs::File::create("app.log").expect("Failed to create log file");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file);

    fmt()
        .with_writer(non_blocking)
        .init();

    // Keep _guard alive for the lifetime of the application
}
```

## Time-Based Rotation

### Daily Rotation

Rotate logs daily:

```rust
use tracing_subscriber::fmt;
use tracing_appender::rolling;

fn main() {
    let file_appender = rolling::daily("./logs", "app.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    fmt()
        .with_writer(non_blocking)
        .init();
}
```

### Hourly Rotation

Rotate logs hourly:

```rust
use tracing_subscriber::fmt;
use tracing_appender::rolling;

fn main() {
    let file_appender = rolling::hourly("./logs", "app.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    fmt()
        .with_writer(non_blocking)
        .init();
}
```

### Minutely Rotation

Rotate logs every minute (for testing):

```rust
use tracing_subscriber::fmt;
use tracing_appender::rolling;

fn main() {
    let file_appender = rolling::minutely("./logs", "app.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    fmt()
        .with_writer(non_blocking)
        .init();
}
```

## Multiple Log Files

### Separate Error Logs

Write errors to a separate file:

```rust
use tracing_subscriber::fmt;
use tracing_appender::rolling;

fn main() {
    let info_appender = rolling::daily("./logs", "info.log");
    let error_appender = rolling::daily("./logs", "error.log");

    let (info_non_blocking, _info_guard) = tracing_appender::non_blocking(info_appender);
    let (error_non_blocking, _error_guard) = tracing_appender::non_blocking(error_appender);

    // Configure separate writers for different levels
    fmt()
        .with_writer(info_non_blocking)
        .init();
}
```

### Layered Output

Write to multiple destinations:

```rust
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt};
use tracing_appender::rolling;

fn main() {
    let file_appender = rolling::daily("./logs", "app.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    let file_layer = fmt::layer()
        .with_writer(non_blocking)
        .json();

    let stdout_layer = fmt::layer()
        .with_writer(std::io::stdout);

    tracing_subscriber::registry()
        .with(file_layer)
        .with(stdout_layer)
        .init();
}
```

## Log File Naming

### Standard Naming Convention

Use consistent naming for rotated logs:

```
app.log              # Current log file
app.log.2024-01-15   # Daily rotation
app.log.2024-01-15.1 # Multiple rotations per day
```

### Custom Naming

Implement custom naming:

```rust
use tracing_appender::rolling::RollingFileAppender;
use std::path::PathBuf;

fn create_custom_appender() -> RollingFileAppender {
    let directory = PathBuf::from("./logs");
    let filename = "app.log";

    rolling::daily(directory, filename)
}
```

## Retention Policies

### Manual Cleanup

Remove old log files:

```rust
use std::fs;
use std::path::Path;
use std::time::SystemTime;

fn cleanup_old_logs(log_dir: &str, max_age_days: u64) {
    let now = SystemTime::now();
    let max_age = std::time::Duration::from_secs(max_age_days * 24 * 3600);

    if let Ok(entries) = fs::read_dir(log_dir) {
        for entry in entries.flatten() {
            if let Ok(metadata) = entry.metadata() {
                if let Ok(modified) = metadata.modified() {
                    if let Ok(age) = now.duration_since(modified) {
                        if age > max_age {
                            let _ = fs::remove_file(entry.path());
                        }
                    }
                }
            }
        }
    }
}
```

### Scheduled Cleanup

Run cleanup periodically:

```rust
use tokio::time::{interval, Duration};

#[tokio::main]
async fn main() {
    // Cleanup every hour
    let mut cleanup_interval = interval(Duration::from_secs(3600));

    loop {
        cleanup_interval.tick().await;
        cleanup_old_logs("./logs", 7); // Keep 7 days
    }
}
```

## Compression

### Gzip Compression

Compress rotated logs:

```rust
use std::fs::File;
use std::io::Write;
use flate2::Compression;
use flate2::write::GzEncoder;

fn compress_log_file(input_path: &str, output_path: &str) -> std::io::Result<()> {
    let input = std::fs::read(input_path)?;
    let file = File::create(output_path)?;
    let mut encoder = GzEncoder::new(file, Compression::default());
    encoder.write_all(&input)?;
    encoder.finish()?;
    Ok(())
}
```

### Post-Rotation Compression

Compress logs after rotation:

```rust
use std::process::Command;

fn compress_rotated_logs(log_dir: &str) {
    let output = Command::new("gzip")
        .arg("-r")
        .arg(log_dir)
        .output();

    match output {
        Ok(_) => println!("Logs compressed successfully"),
        Err(e) => eprintln!("Failed to compress logs: {}", e),
    }
}
```

## Configuration

### Environment-Based Configuration

Configure logging based on environment:

```rust
use tracing_subscriber::fmt;
use tracing_appender::rolling;

fn setup_logging() {
    let log_level = std::env::var("LOG_LEVEL").unwrap_or_else(|_| "info".to_string());
    let log_dir = std::env::var("LOG_DIR").unwrap_or_else(|_| "./logs".to_string());

    let file_appender = rolling::daily(&log_dir, "app.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    fmt()
        .with_writer(non_blocking)
        .with_env_filter(log_level)
        .init();
}
```

### Configuration File

Load logging configuration from file:

```rust
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct LogConfig {
    level: String,
    directory: String,
    rotation: String,  // "daily", "hourly", "minutely"
    format: String,    // "json", "compact", "full"
}

fn load_log_config(path: &str) -> Result<LogConfig, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(path)?;
    let config = toml::from_str(&content)?;
    Ok(config)
}
```

## Best Practices

### Disk Space Management

Monitor and manage disk space:

```rust
use std::fs;

fn check_disk_space(log_dir: &str) -> Result<u64, Box<dyn std::error::Error>> {
    let mut total_size = 0;

    for entry in fs::read_dir(log_dir)? {
        let entry = entry?;
        let metadata = entry.metadata()?;
        total_size += metadata.len();
    }

    Ok(total_size)
}
```

### Monitoring Log Files

Track log file growth:

```rust
use tracing::warn;
use std::fs;

fn monitor_log_size(log_dir: &str, max_size_mb: u64) {
    if let Ok(size) = check_disk_space(log_dir) {
        let size_mb = size / (1024 * 1024);
        if size_mb > max_size_mb {
            warn!(
                size_mb = size_mb,
                max_size_mb = max_size_mb,
                "Log directory exceeds maximum size"
            );
        }
    }
}
```

### Retention Strategy

Implement a retention strategy:

```rust
fn setup_retention_policy() {
    // Keep logs for 30 days
    let retention_days = 30;

    // Run cleanup daily
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(
            std::time::Duration::from_secs(24 * 3600)
        );

        loop {
            interval.tick().await;
            cleanup_old_logs("./logs", retention_days as u64);
        }
    });
}
```

## Troubleshooting

### Logs Not Rotating

Ensure appender is created correctly:

```rust
// ✅ Correct - creates rotating appender
let appender = rolling::daily("./logs", "app.log");

// ❌ Wrong - creates static file
let file = std::fs::File::create("app.log");
```

### Disk Space Issues

Implement aggressive cleanup:

```rust
fn aggressive_cleanup() {
    // Keep only 3 days of logs
    cleanup_old_logs("./logs", 3);

    // Compress remaining logs
    compress_rotated_logs("./logs");
}
```

### Performance Impact

Use non-blocking writers:

```rust
let (non_blocking, _guard) = tracing_appender::non_blocking(appender);
```

## Related Topics

- **[Structured Logging](./structured-logging.md)** - Logging framework
- **[Observability Setup](./observability-setup.md)** - Complete setup
- **[CLI Logging](./cli-logging.md)** - CLI-specific patterns

## Resources

- [Tracing-Appender Documentation](https://docs.rs/tracing-appender)
- [Tokio Tutorial on Logging](https://tokio.rs/tokio/tutorial/tracing)

