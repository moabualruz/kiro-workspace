# Async/Await and Concurrency in Rust

## Overview

Rust's async/await system enables high-performance concurrent applications. This guide covers futures, tokio runtime, async functions in traits (Rust 2024), concurrency primitives, timeouts, cancel-safety, and performance optimization.

## Key Concepts

- **Future**: A value that may not be ready yet
- **Async Function**: Function that returns a Future
- **Await**: Suspends execution until a Future completes
- **Tokio**: Async runtime for Rust
- **Cancel-Safety**: Ensuring operations can be safely cancelled
- **Structured Concurrency**: Managing concurrent tasks with clear lifetimes
- **Arc<RwLock<T>>**: Shared mutable state for async code

## Async/Await Fundamentals

### Basic Async Functions

```rust
// Simple async function
async fn fetch_data(url: &str) -> Result<String, String> {
    // Simulate async operation
    Ok(format!("Data from {}", url))
}

// Async function with await
async fn process() -> Result<(), String> {
    let data = fetch_data("http://example.com").await?;
    println!("Got: {}", data);
    Ok(())
}

// Async function returning multiple values
async fn fetch_multiple() -> (String, String) {
    let a = fetch_data("url1").await.unwrap_or_default();
    let b = fetch_data("url2").await.unwrap_or_default();
    (a, b)
}
```

### Futures

```rust
use std::future::Future;

// Function returning a Future
fn fetch_future(url: &str) -> impl Future<Output = Result<String, String>> {
    async move {
        Ok(format!("Data from {}", url))
    }
}

// Trait bound with Future
fn process_future<F: Future<Output = i32>>(future: F) {
    // Can't directly use future here without executor
}

// Spawning a future
#[tokio::main]
async fn main() {
    let future = fetch_future("http://example.com");
    let result = future.await;
    println!("{:?}", result);
}
```

## Tokio Runtime

### Basic Tokio Usage

```rust
// Single-threaded runtime
#[tokio::main]
async fn main() {
    println!("Hello from async!");
}

// Multi-threaded runtime (default)
#[tokio::main(flavor = "multi_thread", worker_threads = 4)]
async fn main() {
    println!("Running on multiple threads");
}

// Current thread runtime
#[tokio::main(flavor = "current_thread")]
async fn main() {
    println!("Running on current thread");
}
```

### Spawning Tasks

```rust
#[tokio::main]
async fn main() {
    // Spawn a task
    let handle = tokio::spawn(async {
        println!("Task running");
        42
    });
    
    // Wait for task to complete
    let result = handle.await.unwrap();
    println!("Task result: {}", result);
    
    // Spawn multiple tasks
    let mut handles = vec![];
    for i in 0..5 {
        let handle = tokio::spawn(async move {
            println!("Task {}", i);
            i
        });
        handles.push(handle);
    }
    
    // Wait for all tasks
    for handle in handles {
        let _ = handle.await;
    }
}
```

## Concurrency Primitives

### tokio::join!

```rust
#[tokio::main]
async fn main() {
    // Run multiple futures concurrently
    let (result1, result2) = tokio::join!(
        fetch_data("url1"),
        fetch_data("url2")
    );
    
    println!("Result 1: {:?}", result1);
    println!("Result 2: {:?}", result2);
}

// With error handling
#[tokio::main]
async fn main() -> Result<(), String> {
    let (result1, result2) = tokio::join!(
        fetch_data("url1"),
        fetch_data("url2")
    );
    
    result1?;
    result2?;
    Ok(())
}
```

### tokio::select!

```rust
#[tokio::main]
async fn main() {
    tokio::select! {
        result = fetch_data("url1") => {
            println!("URL1 completed first: {:?}", result);
        }
        result = fetch_data("url2") => {
            println!("URL2 completed first: {:?}", result);
        }
    }
}

// With timeout
#[tokio::main]
async fn main() {
    tokio::select! {
        result = fetch_data("url1") => {
            println!("Got result: {:?}", result);
        }
        _ = tokio::time::sleep(tokio::time::Duration::from_secs(5)) => {
            println!("Timeout!");
        }
    }
}
```

### Channels

```rust
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    // Create channel
    let (tx, mut rx) = mpsc::channel(100);
    
    // Spawn sender task
    tokio::spawn(async move {
        for i in 0..5 {
            tx.send(i).await.unwrap();
        }
    });
    
    // Receive messages
    while let Some(msg) = rx.recv().await {
        println!("Received: {}", msg);
    }
}

// Broadcast channel
use tokio::sync::broadcast;

#[tokio::main]
async fn main() {
    let (tx, _rx) = broadcast::channel(100);
    
    // Multiple subscribers
    let tx1 = tx.clone();
    let tx2 = tx.clone();
    
    tokio::spawn(async move {
        let mut rx = tx1.subscribe();
        while let Ok(msg) = rx.recv().await {
            println!("Subscriber 1: {}", msg);
        }
    });
    
    tokio::spawn(async move {
        let mut rx = tx2.subscribe();
        while let Ok(msg) = rx.recv().await {
            println!("Subscriber 2: {}", msg);
        }
    });
    
    // Send messages
    let _ = tx.send("Hello");
}
```

## Shared State

### Arc<RwLock<T>>

```rust
use std::sync::Arc;
use tokio::sync::RwLock;

#[tokio::main]
async fn main() {
    let counter = Arc::new(RwLock::new(0));
    
    // Spawn multiple tasks
    let mut handles = vec![];
    for _ in 0..5 {
        let counter = Arc::clone(&counter);
        let handle = tokio::spawn(async move {
            for _ in 0..10 {
                let mut count = counter.write().await;
                *count += 1;
            }
        });
        handles.push(handle);
    }
    
    // Wait for all tasks
    for handle in handles {
        handle.await.unwrap();
    }
    
    let final_count = counter.read().await;
    println!("Final count: {}", *final_count);  // 50
}
```

### Arc<Mutex<T>>

```rust
use std::sync::Arc;
use tokio::sync::Mutex;

#[tokio::main]
async fn main() {
    let data = Arc::new(Mutex::new(vec![]));
    
    // Spawn tasks that modify shared data
    let mut handles = vec![];
    for i in 0..5 {
        let data = Arc::clone(&data);
        let handle = tokio::spawn(async move {
            let mut vec = data.lock().await;
            vec.push(i);
        });
        handles.push(handle);
    }
    
    // Wait for all tasks
    for handle in handles {
        handle.await.unwrap();
    }
    
    let final_data = data.lock().await;
    println!("Final data: {:?}", *final_data);
}
```

### Atomics

```rust
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

#[tokio::main]
async fn main() {
    let counter = Arc::new(AtomicU32::new(0));
    
    let mut handles = vec![];
    for _ in 0..5 {
        let counter = Arc::clone(&counter);
        let handle = tokio::spawn(async move {
            for _ in 0..10 {
                counter.fetch_add(1, Ordering::SeqCst);
            }
        });
        handles.push(handle);
    }
    
    for handle in handles {
        handle.await.unwrap();
    }
    
    println!("Final count: {}", counter.load(Ordering::SeqCst));  // 50
}
```

## Timeouts and Cancellation

### Timeouts

```rust
use tokio::time::{sleep, Duration, timeout};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Using timeout
    let result = timeout(
        Duration::from_secs(5),
        fetch_data("http://example.com")
    ).await;
    
    match result {
        Ok(Ok(data)) => println!("Got data: {}", data),
        Ok(Err(e)) => println!("Error: {}", e),
        Err(_) => println!("Timeout!"),
    }
    
    Ok(())
}

// Using select! with timeout
#[tokio::main]
async fn main() {
    tokio::select! {
        result = fetch_data("url") => {
            println!("Result: {:?}", result);
        }
        _ = sleep(Duration::from_secs(5)) => {
            println!("Timeout!");
        }
    }
}
```

### Graceful Shutdown

```rust
use tokio::sync::broadcast;

#[tokio::main]
async fn main() {
    let (shutdown_tx, _) = broadcast::channel(1);
    
    // Spawn worker tasks
    let mut handles = vec![];
    for i in 0..3 {
        let mut shutdown_rx = shutdown_tx.subscribe();
        let handle = tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = shutdown_rx.recv() => {
                        println!("Worker {} shutting down", i);
                        break;
                    }
                    _ = tokio::time::sleep(tokio::time::Duration::from_secs(1)) => {
                        println!("Worker {} working", i);
                    }
                }
            }
        });
        handles.push(handle);
    }
    
    // Let workers run for a bit
    tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
    
    // Signal shutdown
    let _ = shutdown_tx.send(());
    
    // Wait for all workers
    for handle in handles {
        let _ = handle.await;
    }
}
```

## Cancel-Safety

Cancel-safe operations can be safely cancelled without leaving the system in an inconsistent state:

```rust
// ✅ Cancel-safe: operation is atomic
async fn atomic_operation(data: &Arc<Mutex<Vec<i32>>>) {
    let mut vec = data.lock().await;
    vec.push(42);
    // If cancelled here, either push happened or didn't
}

// ❌ Not cancel-safe: partial state
async fn not_cancel_safe(data: &Arc<Mutex<Vec<i32>>>) {
    let mut vec = data.lock().await;
    vec.push(1);
    drop(vec);  // Release lock
    
    // If cancelled here, we have partial state
    let mut vec = data.lock().await;
    vec.push(2);
}

// ✅ Cancel-safe with select!
#[tokio::main]
async fn main() {
    let data = Arc::new(Mutex::new(vec![]));
    let mut shutdown_rx = tokio::sync::broadcast::channel(1).1;
    
    loop {
        tokio::select! {
            _ = shutdown_rx.recv() => {
                println!("Shutting down");
                break;
            }
            _ = process_item(&data) => {
                // Process item
            }
        }
    }
}

async fn process_item(data: &Arc<Mutex<Vec<i32>>>) {
    let mut vec = data.lock().await;
    vec.push(42);
}
```

## Async Functions in Traits (Rust 2024)

```rust
// Rust 2024: async functions in traits
#[async_trait::async_trait]
trait AsyncHandler {
    async fn handle(&self, data: &str) -> Result<String, String>;
}

struct MyHandler;

#[async_trait::async_trait]
impl AsyncHandler for MyHandler {
    async fn handle(&self, data: &str) -> Result<String, String> {
        Ok(format!("Handled: {}", data))
    }
}

// Using async trait
#[tokio::main]
async fn main() {
    let handler = MyHandler;
    let result = handler.handle("test").await;
    println!("{:?}", result);
}
```

## Best Practices

### 1. Use tokio::spawn for Independent Tasks

```rust
// ✅ Spawn independent tasks
#[tokio::main]
async fn main() {
    let handle1 = tokio::spawn(async { fetch_data("url1").await });
    let handle2 = tokio::spawn(async { fetch_data("url2").await });
    
    let result1 = handle1.await.unwrap();
    let result2 = handle2.await.unwrap();
}

// ❌ Sequential execution
#[tokio::main]
async fn main() {
    let result1 = fetch_data("url1").await;
    let result2 = fetch_data("url2").await;
}
```

### 2. Use tokio::join! for Related Tasks

```rust
// ✅ Related tasks with join!
#[tokio::main]
async fn main() {
    let (result1, result2) = tokio::join!(
        fetch_data("url1"),
        fetch_data("url2")
    );
}
```

### 3. Prefer Arc<RwLock<T>> for Read-Heavy Workloads

```rust
// ✅ RwLock for read-heavy
let data = Arc::new(RwLock::new(vec![]));

// Multiple readers
let read1 = data.read().await;
let read2 = data.read().await;

// ✅ Mutex for write-heavy
let data = Arc::new(Mutex::new(vec![]));
```

### 4. Document Cancel-Safety

```rust
/// Processes data asynchronously.
///
/// # Cancel-Safety
/// This function is cancel-safe. If cancelled, no partial state is left.
async fn process_data(data: &str) -> Result<String, String> {
    Ok(data.to_uppercase())
}
```

### 5. Use Structured Concurrency

```rust
// ✅ Structured: clear task lifetime
#[tokio::main]
async fn main() {
    let mut handles = vec![];
    
    for i in 0..5 {
        let handle = tokio::spawn(async move {
            println!("Task {}", i);
        });
        handles.push(handle);
    }
    
    for handle in handles {
        let _ = handle.await;
    }
}
```

## Common Pitfalls

### 1. Blocking in Async Code

```rust
// ❌ Blocks the runtime
#[tokio::main]
async fn main() {
    std::thread::sleep(std::time::Duration::from_secs(1));  // Bad!
}

// ✅ Use async sleep
#[tokio::main]
async fn main() {
    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
}
```

### 2. Forgetting to Await

```rust
// ❌ Future not awaited
#[tokio::main]
async fn main() {
    let future = fetch_data("url");  // Does nothing
}

// ✅ Await the future
#[tokio::main]
async fn main() {
    let result = fetch_data("url").await;
}
```

### 3. Holding Locks Across Await Points

```rust
// ❌ Lock held across await
async fn bad_example(data: &Arc<Mutex<Vec<i32>>>) {
    let mut vec = data.lock().await;
    fetch_data("url").await;  // Lock held during fetch!
    vec.push(42);
}

// ✅ Release lock before await
async fn good_example(data: &Arc<Mutex<Vec<i32>>>) {
    {
        let mut vec = data.lock().await;
        vec.push(42);
    }  // Lock released here
    fetch_data("url").await;
}
```

### 4. Not Handling Panics in Spawned Tasks

```rust
// ❌ Panic in spawned task is ignored
#[tokio::main]
async fn main() {
    tokio::spawn(async {
        panic!("Task panicked!");
    });
}

// ✅ Handle task result
#[tokio::main]
async fn main() {
    let handle = tokio::spawn(async {
        panic!("Task panicked!");
    });
    
    match handle.await {
        Ok(_) => println!("Task succeeded"),
        Err(e) => println!("Task failed: {}", e),
    }
}
```

## Related Topics

- [Generics and Traits](./generics-and-traits.md) - Generic async functions
- [Lifetimes](./lifetimes.md) - Lifetimes in async code
- [Error Handling](./error-handling.md) - Error handling in async
- [Functional Programming](./functional-programming.md) - Async iterators
