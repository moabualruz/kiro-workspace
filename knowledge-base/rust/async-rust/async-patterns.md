# Async Patterns

## Overview

This document covers common patterns and idioms for writing async Rust code. These patterns help you structure async applications effectively, handle errors, manage concurrency, and write maintainable code.

## Key Concepts

- **Structured Concurrency**: Organizing concurrent tasks with clear lifetimes
- **Error Propagation**: Handling errors in async contexts
- **Cancellation**: Gracefully stopping async operations
- **Timeouts**: Limiting how long operations can take
- **Backpressure**: Managing flow when producers are faster than consumers
- **Graceful Shutdown**: Cleanly stopping all tasks

## Structured Concurrency

### Join Pattern

Run multiple futures concurrently and wait for all to complete:

```rust
#[tokio::main]
async fn main() {
    let (result1, result2) = tokio::join!(
        async { 1 + 1 },
        async { 2 + 2 }
    );
    
    println!("Results: {}, {}", result1, result2);
}
```

### Select Pattern

Wait for the first future to complete:

```rust
#[tokio::main]
async fn main() {
    tokio::select! {
        result = async { 1 + 1 } => {
            println!("First completed: {}", result);
        }
        result = async { 2 + 2 } => {
            println!("Second completed: {}", result);
        }
    }
}
```

### Spawning Tasks

Spawn independent tasks that run concurrently:

```rust
#[tokio::main]
async fn main() {
    let handle1 = tokio::spawn(async {
        println!("Task 1");
        1
    });
    
    let handle2 = tokio::spawn(async {
        println!("Task 2");
        2
    });
    
    let result1 = handle1.await.unwrap();
    let result2 = handle2.await.unwrap();
    
    println!("Results: {}, {}", result1, result2);
}
```

## Error Handling

### Propagating Errors

Use the `?` operator in async functions:

```rust
async fn may_fail() -> Result<i32, String> {
    Err("Something went wrong".to_string())
}

async fn caller() -> Result<i32, String> {
    let result = may_fail().await?;
    Ok(result + 1)
}
```

### Handling Errors in Spawned Tasks

Spawned tasks return `Result<T, JoinError>`:

```rust
#[tokio::main]
async fn main() {
    let handle = tokio::spawn(async {
        Err::<i32, _>("Task failed")
    });
    
    match handle.await {
        Ok(Ok(value)) => println!("Success: {}", value),
        Ok(Err(e)) => println!("Task error: {}", e),
        Err(e) => println!("Join error: {}", e),
    }
}
```

### Collecting Results

Collect results from multiple tasks:

```rust
#[tokio::main]
async fn main() {
    let handles: Vec<_> = (0..3)
        .map(|i| tokio::spawn(async move { i * 2 }))
        .collect();
    
    let results: Vec<_> = futures::future::try_join_all(handles)
        .await
        .unwrap()
        .into_iter()
        .collect();
    
    println!("Results: {:?}", results);
}
```

## Cancellation and Timeouts

### Timeout Pattern

Limit how long an operation can take:

```rust
use tokio::time::{timeout, Duration};

#[tokio::main]
async fn main() {
    match timeout(Duration::from_secs(1), async {
        // Long-running operation
        tokio::time::sleep(Duration::from_secs(2)).await;
        42
    }).await {
        Ok(result) => println!("Completed: {}", result),
        Err(_) => println!("Timed out"),
    }
}
```

### Select with Timeout

Combine select with timeout:

```rust
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    tokio::select! {
        result = async { 1 + 1 } => {
            println!("Completed: {}", result);
        }
        _ = sleep(Duration::from_secs(1)) => {
            println!("Timed out");
        }
    }
}
```

### Cancellation Token

Use cancellation tokens for graceful cancellation:

```rust
use tokio_util::sync::CancellationToken;

#[tokio::main]
async fn main() {
    let token = CancellationToken::new();
    let token_clone = token.clone();
    
    let task = tokio::spawn(async move {
        tokio::select! {
            _ = token_clone.cancelled() => {
                println!("Task cancelled");
            }
            _ = async {
                // Long-running operation
                tokio::time::sleep(std::time::Duration::from_secs(10)).await;
            } => {
                println!("Task completed");
            }
        }
    });
    
    // Cancel the task after 1 second
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    token.cancel();
    
    task.await.unwrap();
}
```

## Backpressure

### Producer-Consumer Pattern

Handle backpressure when producer is faster than consumer:

```rust
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(10);  // Buffer size of 10
    
    // Producer
    tokio::spawn(async move {
        for i in 0..100 {
            // This will block if buffer is full
            tx.send(i).await.unwrap();
        }
    });
    
    // Consumer
    while let Some(value) = rx.recv().await {
        println!("Received: {}", value);
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
}
```

### Bounded Channels

Use bounded channels to apply backpressure:

```rust
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(5);  // Small buffer
    
    // Producer will block when buffer is full
    for i in 0..10 {
        tx.send(i).await.unwrap();
    }
}
```

## Graceful Shutdown

### Shutdown Signal

Implement graceful shutdown:

```rust
use tokio::sync::broadcast;

#[tokio::main]
async fn main() {
    let (tx, _rx) = broadcast::channel(1);
    
    // Spawn tasks
    let mut handles = vec![];
    for i in 0..3 {
        let mut rx = tx.subscribe();
        let handle = tokio::spawn(async move {
            tokio::select! {
                _ = rx.recv() => {
                    println!("Task {} shutting down", i);
                }
                _ = async {
                    // Task work
                    loop {
                        println!("Task {} working", i);
                        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                    }
                } => {}
            }
        });
        handles.push(handle);
    }
    
    // Wait a bit then shutdown
    tokio::time::sleep(std::time::Duration::from_secs(3)).await;
    let _ = tx.send(());
    
    // Wait for all tasks to complete
    for handle in handles {
        handle.await.unwrap();
    }
}
```

## Common Patterns

### Request-Response Pattern

Implement request-response communication:

```rust
use tokio::sync::oneshot;

async fn handle_request(request: i32) -> i32 {
    request * 2
}

#[tokio::main]
async fn main() {
    let (tx, rx) = oneshot::channel();
    
    tokio::spawn(async move {
        let response = handle_request(21).await;
        tx.send(response).unwrap();
    });
    
    let response = rx.await.unwrap();
    println!("Response: {}", response);
}
```

### Fan-Out Pattern

Send the same message to multiple receivers:

```rust
use tokio::sync::broadcast;

#[tokio::main]
async fn main() {
    let (tx, _rx) = broadcast::channel(10);
    
    // Multiple subscribers
    for i in 0..3 {
        let mut rx = tx.subscribe();
        tokio::spawn(async move {
            while let Ok(msg) = rx.recv().await {
                println!("Subscriber {} received: {}", i, msg);
            }
        });
    }
    
    // Send messages
    for i in 0..5 {
        tx.send(i).unwrap();
    }
}
```

### Worker Pool Pattern

Implement a worker pool:

```rust
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(10);
    
    // Spawn workers
    for worker_id in 0..3 {
        let mut rx = rx.clone();
        tokio::spawn(async move {
            while let Some(task) = rx.recv().await {
                println!("Worker {} processing task: {}", worker_id, task);
            }
        });
    }
    drop(rx);  // Drop the original receiver
    
    // Send tasks
    for i in 0..10 {
        tx.send(i).await.unwrap();
    }
}
```

## Common Pitfalls

### ❌ Blocking in Async Code

```rust
// ❌ This blocks the runtime
#[tokio::main]
async fn main() {
    std::thread::sleep(Duration::from_secs(1));
}

// ✅ Use async sleep
#[tokio::main]
async fn main() {
    tokio::time::sleep(Duration::from_secs(1)).await;
}
```

### ❌ Forgetting to Await

```rust
// ❌ This doesn't execute the future
#[tokio::main]
async fn main() {
    let future = async { 42 };
    // future is never awaited
}

// ✅ Await the future
#[tokio::main]
async fn main() {
    let result = async { 42 }.await;
}
```

### ❌ Holding Locks Across Await Points

```rust
// ❌ This can cause deadlocks
#[tokio::main]
async fn main() {
    let mutex = tokio::sync::Mutex::new(42);
    let guard = mutex.lock().await;
    some_future().await;  // Holding lock across await!
}

// ✅ Drop the lock before awaiting
#[tokio::main]
async fn main() {
    let mutex = tokio::sync::Mutex::new(42);
    {
        let guard = mutex.lock().await;
        // Use guard
    }  // Lock dropped here
    some_future().await;
}
```

## Best Practices

1. **Use structured concurrency** - Use tokio::join! or tokio::select!
2. **Handle errors properly** - Use Result and the ? operator
3. **Avoid blocking operations** - Use async alternatives
4. **Use timeouts** - Prevent operations from hanging indefinitely
5. **Implement graceful shutdown** - Allow tasks to clean up
6. **Monitor performance** - Use profiling tools to identify bottlenecks

## Related Topics

- [Futures and Async/Await](./futures-and-async.md) - Core async concepts
- [Executors and Runtimes](./executors-and-runtimes.md) - How futures are executed
- [Concurrency Primitives](./concurrency-primitives.md) - Channels, Arc, Mutex
- [Async/Await Best Practices](../../best-practices/rust/async-concurrency.md) - Practical guidance
