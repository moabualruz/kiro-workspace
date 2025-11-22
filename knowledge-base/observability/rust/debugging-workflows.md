# Debugging Workflows in Rust

## Overview

Debugging async Rust applications requires specialized techniques and tools. This guide covers debugging workflows using tokio-console, tracing, log analysis, and common debugging patterns for identifying and fixing issues in production systems.

## Key Concepts

- **Tokio-Console**: Real-time async task monitoring
- **Log Analysis**: Extracting insights from logs
- **Profiling**: Identifying performance bottlenecks
- **Tracing**: Following request paths
- **Debugging Patterns**: Common issues and solutions

## Tokio-Console

### Setup

Enable tokio-console for debugging:

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
console-subscriber = "0.4"
tracing = "0.1"
```

### Initialization

Initialize console-subscriber:

```rust
#[tokio::main]
async fn main() {
    console_subscriber::init();

    // Your application code
}
```

### Running Console

Start your application and connect console:

```bash
# Terminal 1: Run your application
cargo run

# Terminal 2: Connect console
tokio-console
```

### Monitoring Tasks

View real-time task information:

- **Tasks List**: All active tasks
- **Task Details**: Individual task state
- **Resource Usage**: CPU and memory per task
- **Blocking Operations**: Identify blocking calls

### Common Issues

#### Deadlocks

Identify deadlocks with tokio-console:

```rust
use tokio::sync::Mutex;

async fn deadlock_example() {
    let lock1 = Mutex::new(1);
    let lock2 = Mutex::new(2);

    // Task 1: Lock lock1, then lock2
    let t1 = tokio::spawn(async {
        let _l1 = lock1.lock().await;
        let _l2 = lock2.lock().await;
    });

    // Task 2: Lock lock2, then lock1 (deadlock!)
    let t2 = tokio::spawn(async {
        let _l2 = lock2.lock().await;
        let _l1 = lock1.lock().await;
    });

    // tokio-console will show tasks waiting on locks
}
```

#### Starvation

Detect task starvation:

```rust
async fn starvation_example() {
    // CPU-bound task starving other tasks
    tokio::spawn(async {
        loop {
            // Busy loop without yielding
            for _ in 0..1_000_000 {
                // CPU work
            }
        }
    });

    // This task may not get scheduled
    tokio::spawn(async {
        println!("This may not run!");
    });
}
```

## Log Analysis

### Filtering Logs

Extract relevant logs:

```bash
# Show only errors
grep "ERROR" app.log

# Show logs for specific user
grep "user_id=123" app.log

# Show logs in time range
grep "2024-01-15" app.log | grep "ERROR"
```

### Structured Log Parsing

Parse JSON logs:

```bash
# Extract specific fields
cat app.log | jq '.user_id, .operation'

# Filter by field value
cat app.log | jq 'select(.level == "ERROR")'

# Count errors by type
cat app.log | jq '.error_type' | sort | uniq -c
```

### Log Correlation

Track request through logs:

```bash
# Find all logs for correlation ID
grep "correlation_id=abc-123" app.log

# Show timeline for request
grep "correlation_id=abc-123" app.log | cut -d' ' -f1-2
```

## Debugging Patterns

### Identifying Slow Operations

Track operation duration:

```rust
use tracing::info;
use std::time::Instant;

async fn slow_operation() {
    let start = Instant::now();

    // Operation
    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;

    let elapsed = start.elapsed();
    if elapsed.as_secs() > 1 {
        info!(
            duration_ms = elapsed.as_millis(),
            "Slow operation detected"
        );
    }
}
```

### Finding Memory Leaks

Monitor memory growth:

```rust
use tracing::warn;

async fn monitor_memory() {
    let mut interval = tokio::time::interval(
        tokio::time::Duration::from_secs(60)
    );

    let mut last_memory = 0;

    loop {
        interval.tick().await;

        // Get current memory usage
        if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
            for line in status.lines() {
                if line.starts_with("VmRSS:") {
                    if let Ok(memory) = line.split_whitespace()
                        .nth(1)
                        .unwrap_or("0")
                        .parse::<u64>() {
                        if memory > last_memory * 2 {
                            warn!(
                                memory_kb = memory,
                                "Memory usage doubled"
                            );
                        }
                        last_memory = memory;
                    }
                }
            }
        }
    }
}
```

### Detecting Blocking Operations

Find blocking calls in async code:

```rust
use tracing::warn;

async fn detect_blocking() {
    let start = std::time::Instant::now();

    // Blocking operation (wrong!)
    std::thread::sleep(std::time::Duration::from_millis(100));

    let elapsed = start.elapsed();
    if elapsed.as_millis() > 10 {
        warn!(
            duration_ms = elapsed.as_millis(),
            "Blocking operation detected"
        );
    }
}
```

### Debugging Panics

Capture panic information:

```rust
use std::panic;

fn setup_panic_handler() {
    panic::set_hook(Box::new(|panic_info| {
        let msg = if let Some(s) = panic_info.payload().downcast_ref::<&str>() {
            *s
        } else if let Some(s) = panic_info.payload().downcast_ref::<String>() {
            s.as_str()
        } else {
            "Unknown panic"
        };

        let location = panic_info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_else(|| "Unknown location".to_string());

        eprintln!("Panic: {} at {}", msg, location);
    }));
}
```

## Profiling Techniques

### CPU Profiling

Identify CPU bottlenecks:

```bash
# Generate flamegraph
cargo flamegraph

# Profile with perf
perf record -F 99 ./target/release/app
perf report
```

### Memory Profiling

Find memory issues:

```bash
# Use DHAT for memory profiling
DHAT_OUT_FILE=dhat.out valgrind --tool=dhat ./target/release/app
```

### Async Profiling

Profile async operations:

```rust
use tracing::info_span;

async fn profile_operation() {
    let span = info_span!("operation");

    async {
        // Operation
    }
    .instrument(span)
    .await
}
```

## Common Issues and Solutions

### Issue: Tasks Not Running

**Symptoms**: Tasks spawned but not executing

**Debugging**:
```rust
// Use tokio-console to see task state
// Check for blocking operations
// Verify executor is running
```

**Solution**:
```rust
// Ensure non-blocking operations
tokio::task::spawn_blocking(|| {
    // Blocking work
});
```

### Issue: High Latency

**Symptoms**: Requests taking longer than expected

**Debugging**:
```rust
let start = Instant::now();
// Operation
info!(duration_ms = start.elapsed().as_millis(), "Operation");
```

**Solution**:
- Profile with flamegraph
- Check for blocking operations
- Optimize hot paths

### Issue: Memory Growth

**Symptoms**: Memory usage increasing over time

**Debugging**:
```rust
// Monitor memory with /proc/self/status
// Use DHAT for detailed analysis
```

**Solution**:
- Check for memory leaks
- Implement cleanup
- Use weak references

### Issue: Deadlocks

**Symptoms**: Application hangs

**Debugging**:
```rust
// Use tokio-console to see waiting tasks
// Check lock acquisition order
```

**Solution**:
- Use timeout on locks
- Avoid nested locks
- Use channels instead of locks

## Debugging Tools

### Tracing

```rust
use tracing::{debug, info, warn, error};

// Enable with RUST_LOG=debug
```

### Tokio-Console

```bash
# Install
cargo install tokio-console

# Run
tokio-console
```

### Flamegraph

```bash
# Install
cargo install flamegraph

# Generate
cargo flamegraph
```

### Perf

```bash
# Record
perf record -F 99 ./app

# Report
perf report
```

## Best Practices

### Logging Strategy

- Log at appropriate levels
- Include context in logs
- Avoid logging sensitive data
- Use structured logging

### Monitoring

- Monitor key metrics
- Set up alerts
- Track trends
- Analyze patterns

### Testing

- Write tests for edge cases
- Use property-based testing
- Test error conditions
- Load test

## Related Topics

- **[Structured Logging](./structured-logging.md)** - Logging framework
- **[Performance Profiling](./profiling.md)** - Profiling tools
- **[Distributed Tracing](./tracing.md)** - Request tracing

## Resources

- [Tokio-Console](https://github.com/tokio-rs/console)
- [Tracing Documentation](https://docs.rs/tracing)
- [Rust Performance Book](https://nnethercote.github.io/perf-book/)

