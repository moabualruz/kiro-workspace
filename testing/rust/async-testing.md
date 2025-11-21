# Async Testing in Rust

Comprehensive guide to testing async code in Rust, covering tokio test runtime, timeouts, and concurrent test execution.

## Overview

Testing async code requires special handling because async functions return futures that must be awaited. Rust provides the `#[tokio::test]` macro to run async tests with the tokio runtime.

## Basic Async Testing

### Simple Async Test

```rust
#[tokio::test]
async fn test_async_operation() {
    let result = async_operation().await;
    assert_eq!(result, expected_value);
}

async fn async_operation() -> i32 {
    42
}
```

### Multiple Async Operations

```rust
#[tokio::test]
async fn test_multiple_operations() {
    let result1 = operation1().await;
    let result2 = operation2().await;
    
    assert_eq!(result1, 1);
    assert_eq!(result2, 2);
}

async fn operation1() -> i32 { 1 }
async fn operation2() -> i32 { 2 }
```

## Tokio Test Flavors

### Single-Threaded Runtime

```rust
#[tokio::test]
async fn test_single_threaded() {
    // Runs on single-threaded runtime
    let result = async_operation().await;
    assert_eq!(result, 42);
}
```

### Multi-Threaded Runtime

```rust
#[tokio::test(flavor = "multi_thread")]
async fn test_multi_threaded() {
    // Runs on multi-threaded runtime
    let result = async_operation().await;
    assert_eq!(result, 42);
}
```

### Multi-Threaded with Worker Threads

```rust
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn test_with_worker_threads() {
    // Runs on multi-threaded runtime with 4 worker threads
    let result = async_operation().await;
    assert_eq!(result, 42);
}
```

## Testing Concurrent Operations

### Using tokio::join!

```rust
#[tokio::test]
async fn test_concurrent_operations() {
    let (result1, result2) = tokio::join!(
        operation1(),
        operation2()
    );
    
    assert_eq!(result1, 1);
    assert_eq!(result2, 2);
}

async fn operation1() -> i32 { 1 }
async fn operation2() -> i32 { 2 }
```

### Using tokio::select!

```rust
#[tokio::test]
async fn test_select_operations() {
    tokio::select! {
        result = operation1() => {
            assert_eq!(result, 1);
        }
        result = operation2() => {
            assert_eq!(result, 2);
        }
    }
}

async fn operation1() -> i32 { 1 }
async fn operation2() -> i32 { 2 }
```

### Using tokio::spawn

```rust
#[tokio::test]
async fn test_spawned_tasks() {
    let handle1 = tokio::spawn(async {
        operation1().await
    });
    
    let handle2 = tokio::spawn(async {
        operation2().await
    });
    
    let result1 = handle1.await.unwrap();
    let result2 = handle2.await.unwrap();
    
    assert_eq!(result1, 1);
    assert_eq!(result2, 2);
}

async fn operation1() -> i32 { 1 }
async fn operation2() -> i32 { 2 }
```

## Testing Timeouts

### Using tokio::time::timeout

```rust
#[tokio::test]
async fn test_operation_completes_in_time() {
    let result = tokio::time::timeout(
        std::time::Duration::from_secs(1),
        slow_operation()
    ).await;
    
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_operation_times_out() {
    let result = tokio::time::timeout(
        std::time::Duration::from_millis(100),
        very_slow_operation()
    ).await;
    
    assert!(result.is_err());
}

async fn slow_operation() -> i32 {
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    42
}

async fn very_slow_operation() -> i32 {
    tokio::time::sleep(std::time::Duration::from_secs(10)).await;
    42
}
```

### Using tokio::time::sleep

```rust
#[tokio::test]
async fn test_with_delay() {
    let start = std::time::Instant::now();
    
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    
    let elapsed = start.elapsed();
    assert!(elapsed >= std::time::Duration::from_millis(100));
}
```

## Testing Cancellation

### Testing Cancel-Safety

```rust
#[tokio::test]
async fn test_cancellation_safety() {
    let handle = tokio::spawn(async {
        long_running_operation().await
    });
    
    // Let it run for a bit
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    
    // Cancel the task
    handle.abort();
    
    // Verify it was cancelled
    let result = handle.await;
    assert!(result.is_err());
}

async fn long_running_operation() -> i32 {
    for i in 0..1000 {
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    42
}
```

### Testing Cleanup on Cancellation

```rust
#[tokio::test]
async fn test_cleanup_on_cancellation() {
    let (tx, rx) = tokio::sync::mpsc::channel(1);
    
    let handle = tokio::spawn(async move {
        let _guard = DropGuard::new(tx);
        long_running_operation().await
    });
    
    // Let it run for a bit
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    
    // Cancel the task
    handle.abort();
    
    // Verify cleanup happened
    let cleanup_signal = rx.recv().await;
    assert!(cleanup_signal.is_some());
}

struct DropGuard {
    tx: tokio::sync::mpsc::Sender<()>,
}

impl DropGuard {
    fn new(tx: tokio::sync::mpsc::Sender<()>) -> Self {
        DropGuard { tx }
    }
}

impl Drop for DropGuard {
    fn drop(&mut self) {
        let _ = self.tx.try_send(());
    }
}

async fn long_running_operation() -> i32 {
    for i in 0..1000 {
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    42
}
```

## Testing Channels

### Testing mpsc Channel

```rust
#[tokio::test]
async fn test_mpsc_channel() {
    let (tx, mut rx) = tokio::sync::mpsc::channel(10);
    
    // Send message
    tx.send("hello").await.unwrap();
    
    // Receive message
    let message = rx.recv().await.unwrap();
    assert_eq!(message, "hello");
}
```

### Testing broadcast Channel

```rust
#[tokio::test]
async fn test_broadcast_channel() {
    let (tx, mut rx1) = tokio::sync::broadcast::channel(10);
    let mut rx2 = tx.subscribe();
    
    // Send message
    tx.send("hello").unwrap();
    
    // Both receivers get the message
    let msg1 = rx1.recv().await.unwrap();
    let msg2 = rx2.recv().await.unwrap();
    
    assert_eq!(msg1, "hello");
    assert_eq!(msg2, "hello");
}
```

## Testing Async Traits

### Testing Async Methods

```rust
#[async_trait::async_trait]
trait AsyncService {
    async fn process(&self, input: i32) -> i32;
}

struct TestService;

#[async_trait::async_trait]
impl AsyncService for TestService {
    async fn process(&self, input: i32) -> i32 {
        input * 2
    }
}

#[tokio::test]
async fn test_async_trait() {
    let service = TestService;
    let result = service.process(21).await;
    assert_eq!(result, 42);
}
```

## Testing Async Errors

### Testing Error Handling

```rust
#[tokio::test]
async fn test_async_error_handling() {
    let result = failing_operation().await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_async_error_message() {
    let result = failing_operation().await;
    match result {
        Err(e) => assert_eq!(e.to_string(), "operation failed"),
        Ok(_) => panic!("Expected error"),
    }
}

async fn failing_operation() -> Result<i32, String> {
    Err("operation failed".to_string())
}
```

### Using Result in Tests

```rust
#[tokio::test]
async fn test_with_result() -> Result<(), String> {
    let result = async_operation().await?;
    assert_eq!(result, 42);
    Ok(())
}

async fn async_operation() -> Result<i32, String> {
    Ok(42)
}
```

## Testing Async Iterators

### Testing Stream Processing

```rust
use futures::stream::{self, StreamExt};

#[tokio::test]
async fn test_stream_processing() {
    let stream = stream::iter(vec![1, 2, 3, 4, 5]);
    
    let results: Vec<i32> = stream
        .map(|x| x * 2)
        .collect()
        .await;
    
    assert_eq!(results, vec![2, 4, 6, 8, 10]);
}
```

## Best Practices

### 1. Use Appropriate Runtime Flavor

```rust
// For I/O-bound operations
#[tokio::test]
async fn test_io_operations() {
    // Single-threaded is fine
}

// For CPU-bound operations
#[tokio::test(flavor = "multi_thread")]
async fn test_cpu_operations() {
    // Multi-threaded is better
}
```

### 2. Test Timeout Behavior

```rust
#[tokio::test]
async fn test_timeout_handling() {
    let result = tokio::time::timeout(
        std::time::Duration::from_millis(100),
        operation()
    ).await;
    
    assert!(result.is_err());
}

async fn operation() -> i32 {
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    42
}
```

### 3. Test Cancellation Safety

```rust
#[tokio::test]
async fn test_cancellation_safety() {
    let handle = tokio::spawn(async {
        operation().await
    });
    
    handle.abort();
    
    let result = handle.await;
    assert!(result.is_err());
}

async fn operation() -> i32 {
    42
}
```

### 4. Keep Tests Independent

```rust
// Good - each test is independent
#[tokio::test]
async fn test_operation1() {
    let result = operation1().await;
    assert_eq!(result, 1);
}

#[tokio::test]
async fn test_operation2() {
    let result = operation2().await;
    assert_eq!(result, 2);
}

// Bad - tests share state
static mut COUNTER: i32 = 0;

#[tokio::test]
async fn test_increment() {
    unsafe { COUNTER += 1; }
}

#[tokio::test]
async fn test_counter() {
    unsafe { assert_eq!(COUNTER, 1); }
}
```

## Related Documentation

- [Unit Testing](./unit-testing.md) - Unit test patterns
- [Integration Testing](./integration-testing.md) - Integration test patterns
- [Test Fixtures](./test-fixtures.md) - Advanced fixture patterns
- [Test Organization](./test-organization.md) - Project structure for tests

