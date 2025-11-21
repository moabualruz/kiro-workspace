# Concurrency Primitives

## Overview

Concurrency primitives are the building blocks for writing concurrent async code. This document covers channels for communication, Arc for shared ownership, Mutex for mutual exclusion, and atomics for lock-free synchronization.

## Key Concepts

- **Channel**: A communication mechanism between tasks
- **Arc**: Atomic Reference Counting for shared ownership
- **Mutex**: Mutual exclusion lock for protecting shared data
- **RwLock**: Read-write lock allowing multiple readers or one writer
- **Atomic**: Lock-free synchronization primitive
- **Semaphore**: Limiting concurrent access to a resource

## Channels

### MPSC (Multi-Producer, Single-Consumer)

The most common channel type:

```rust
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(10);  // Buffer size of 10
    
    // Spawn a task that sends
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
```

### Bounded vs Unbounded

Bounded channels apply backpressure:

```rust
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    // Bounded channel - send() blocks if buffer is full
    let (tx, _rx) = mpsc::channel(5);
    
    // Unbounded channel - send() never blocks
    let (tx, _rx) = mpsc::unbounded_channel();
}
```

### Broadcast Channel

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

### Oneshot Channel

Send a single message:

```rust
use tokio::sync::oneshot;

#[tokio::main]
async fn main() {
    let (tx, rx) = oneshot::channel();
    
    tokio::spawn(async move {
        tx.send(42).unwrap();
    });
    
    let value = rx.await.unwrap();
    println!("Received: {}", value);
}
```

## Arc (Atomic Reference Counting)

### Shared Ownership

Arc allows multiple tasks to own the same data:

```rust
use std::sync::Arc;

#[tokio::main]
async fn main() {
    let data = Arc::new(vec![1, 2, 3]);
    
    let data1 = Arc::clone(&data);
    let data2 = Arc::clone(&data);
    
    tokio::spawn(async move {
        println!("Task 1: {:?}", data1);
    });
    
    tokio::spawn(async move {
        println!("Task 2: {:?}", data2);
    });
    
    println!("Main: {:?}", data);
}
```

### Arc with Mutex

Combine Arc with Mutex for shared mutable data:

```rust
use std::sync::Arc;
use tokio::sync::Mutex;

#[tokio::main]
async fn main() {
    let counter = Arc::new(Mutex::new(0));
    
    let mut handles = vec![];
    for _ in 0..3 {
        let counter = Arc::clone(&counter);
        let handle = tokio::spawn(async move {
            for _ in 0..10 {
                let mut count = counter.lock().await;
                *count += 1;
            }
        });
        handles.push(handle);
    }
    
    for handle in handles {
        handle.await.unwrap();
    }
    
    println!("Final count: {}", *counter.lock().await);
}
```

## Mutex

### Async Mutex

Tokio's Mutex is async-aware:

```rust
use tokio::sync::Mutex;

#[tokio::main]
async fn main() {
    let data = Mutex::new(42);
    
    let mut guard = data.lock().await;
    *guard += 1;
    println!("Value: {}", *guard);
}
```

### Holding Locks

Be careful not to hold locks across await points:

```rust
// ❌ This can cause issues
async fn bad() {
    let data = Mutex::new(42);
    let guard = data.lock().await;
    some_future().await;  // Holding lock!
}

// ✅ Drop the lock before awaiting
async fn good() {
    let data = Mutex::new(42);
    {
        let guard = data.lock().await;
        // Use guard
    }  // Lock dropped here
    some_future().await;
}
```

## RwLock (Read-Write Lock)

### Multiple Readers

RwLock allows multiple concurrent readers:

```rust
use tokio::sync::RwLock;

#[tokio::main]
async fn main() {
    let data = RwLock::new(42);
    
    // Multiple readers can hold the lock simultaneously
    let read1 = data.read().await;
    let read2 = data.read().await;
    
    println!("Read 1: {}", *read1);
    println!("Read 2: {}", *read2);
}
```

### Exclusive Writer

Only one writer can hold the lock:

```rust
use tokio::sync::RwLock;

#[tokio::main]
async fn main() {
    let data = RwLock::new(42);
    
    // Writer has exclusive access
    let mut write = data.write().await;
    *write += 1;
    println!("Written: {}", *write);
}
```

### When to Use RwLock

Use RwLock when:
- You have many readers and few writers
- Read operations are much more common than writes
- Contention is high

Use Mutex when:
- You have balanced read/write patterns
- Simplicity is more important than performance

## Atomics

### Atomic Types

Lock-free synchronization for simple types:

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[tokio::main]
async fn main() {
    let counter = Arc::new(AtomicUsize::new(0));
    
    let mut handles = vec![];
    for _ in 0..3 {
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
    
    println!("Final count: {}", counter.load(Ordering::SeqCst));
}
```

### Memory Ordering

Different memory orderings for different use cases:

```rust
use std::sync::atomic::{AtomicUsize, Ordering};

// Relaxed - no synchronization
counter.fetch_add(1, Ordering::Relaxed);

// Release - synchronize with acquire
counter.store(1, Ordering::Release);

// Acquire - synchronize with release
let value = counter.load(Ordering::Acquire);

// SeqCst - sequential consistency (strongest)
counter.fetch_add(1, Ordering::SeqCst);
```

## Semaphore

### Limiting Concurrent Access

Use semaphores to limit how many tasks can access a resource:

```rust
use tokio::sync::Semaphore;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    let semaphore = Arc::new(Semaphore::new(3));  // Allow 3 concurrent
    
    let mut handles = vec![];
    for i in 0..10 {
        let semaphore = Arc::clone(&semaphore);
        let handle = tokio::spawn(async move {
            let _permit = semaphore.acquire().await.unwrap();
            println!("Task {} acquired permit", i);
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
            println!("Task {} releasing permit", i);
        });
        handles.push(handle);
    }
    
    for handle in handles {
        handle.await.unwrap();
    }
}
```

## Barrier

### Synchronizing Multiple Tasks

Use barriers to synchronize tasks at a point:

```rust
use tokio::sync::Barrier;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    let barrier = Arc::new(Barrier::new(3));
    
    let mut handles = vec![];
    for i in 0..3 {
        let barrier = Arc::clone(&barrier);
        let handle = tokio::spawn(async move {
            println!("Task {} waiting at barrier", i);
            barrier.wait().await;
            println!("Task {} passed barrier", i);
        });
        handles.push(handle);
    }
    
    for handle in handles {
        handle.await.unwrap();
    }
}
```

## Common Patterns

### Producer-Consumer

```rust
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(10);
    
    // Producer
    tokio::spawn(async move {
        for i in 0..10 {
            tx.send(i).await.unwrap();
        }
    });
    
    // Consumer
    while let Some(value) = rx.recv().await {
        println!("Consumed: {}", value);
    }
}
```

### Worker Pool

```rust
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(10);
    
    // Workers
    for worker_id in 0..3 {
        let mut rx = rx.clone();
        tokio::spawn(async move {
            while let Some(task) = rx.recv().await {
                println!("Worker {} processing: {}", worker_id, task);
            }
        });
    }
    drop(rx);
    
    // Send tasks
    for i in 0..10 {
        tx.send(i).await.unwrap();
    }
}
```

## Common Pitfalls

### ❌ Holding Locks Across Await

```rust
// ❌ This can cause deadlocks
async fn bad() {
    let mutex = Mutex::new(42);
    let guard = mutex.lock().await;
    some_future().await;  // Holding lock!
}

// ✅ Drop the lock before awaiting
async fn good() {
    let mutex = Mutex::new(42);
    {
        let guard = mutex.lock().await;
        // Use guard
    }
    some_future().await;
}
```

### ❌ Using std::sync::Mutex in Async Code

```rust
// ❌ This blocks the runtime
use std::sync::Mutex;

#[tokio::main]
async fn main() {
    let mutex = Mutex::new(42);
    let guard = mutex.lock().unwrap();  // Blocks!
}

// ✅ Use tokio::sync::Mutex
use tokio::sync::Mutex;

#[tokio::main]
async fn main() {
    let mutex = Mutex::new(42);
    let guard = mutex.lock().await;
}
```

## Best Practices

1. **Use channels for communication** - Prefer channels over shared state
2. **Minimize lock duration** - Hold locks for as short as possible
3. **Avoid nested locks** - Can cause deadlocks
4. **Use RwLock for read-heavy workloads** - Better performance than Mutex
5. **Use atomics for simple types** - Lock-free synchronization
6. **Use semaphores to limit concurrency** - Prevent resource exhaustion

## Related Topics

- [Futures and Async/Await](./futures-and-async.md) - Core async concepts
- [Executors and Runtimes](./executors-and-runtimes.md) - How futures are executed
- [Async Patterns](./async-patterns.md) - Common patterns for async code
- [Async/Await Best Practices](../../best-practices/rust/async-concurrency.md) - Practical guidance
