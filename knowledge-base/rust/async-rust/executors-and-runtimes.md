# Executors and Runtimes

## Overview

An executor is responsible for polling futures to completion. A runtime is an executor plus additional services like timers, I/O, and task spawning. This document explains how executors work, the different runtime options available, and how to choose the right one for your application.

## Key Concepts

- **Executor**: A component that polls futures to drive them to completion
- **Runtime**: An executor plus additional services (timers, I/O, task spawning)
- **Task**: A spawned future managed by the runtime
- **Work Stealing**: A scheduling strategy where idle threads steal work from busy threads
- **Blocking Pool**: A separate thread pool for blocking operations
- **Reactor**: The I/O multiplexing component of a runtime

## How Executors Work

### The Execution Loop

An executor repeatedly polls futures until they complete:

```rust
// Simplified executor loop
loop {
    // Poll all ready futures
    for future in &mut futures {
        match future.poll(&mut context) {
            Poll::Ready(value) => {
                // Future completed, remove it
            }
            Poll::Pending => {
                // Future not ready, will be polled again
            }
        }
    }
    
    // Wait for wakers to notify us
    wait_for_wakers();
}
```

### Single-Threaded Executor

A simple executor that runs on a single thread:

```rust
use std::future::Future;
use std::task::{Context, Poll, Wake};
use std::sync::{Arc, Mutex};
use std::collections::VecDeque;

struct SimpleExecutor {
    tasks: VecDeque<Arc<Task>>,
}

impl SimpleExecutor {
    fn run(&mut self) {
        while let Some(task) = self.tasks.pop_front() {
            let mut context = Context::from_waker(&task.waker);
            match task.future.poll(&mut context) {
                Poll::Ready(_) => {
                    // Task completed
                }
                Poll::Pending => {
                    // Task not ready, re-queue it
                    self.tasks.push_back(task);
                }
            }
        }
    }
}
```

### Multi-Threaded Executor

A more complex executor that uses multiple threads:

```rust
// Simplified multi-threaded executor
struct ThreadPoolExecutor {
    threads: Vec<std::thread::JoinHandle<()>>,
    task_queue: Arc<Mutex<VecDeque<Arc<Task>>>>,
}

impl ThreadPoolExecutor {
    fn new(num_threads: usize) -> Self {
        let task_queue = Arc::new(Mutex::new(VecDeque::new()));
        
        let threads = (0..num_threads)
            .map(|_| {
                let queue = Arc::clone(&task_queue);
                std::thread::spawn(move || {
                    loop {
                        let task = queue.lock().unwrap().pop_front();
                        if let Some(task) = task {
                            // Poll the task
                        }
                    }
                })
            })
            .collect();
        
        ThreadPoolExecutor { threads, task_queue }
    }
}
```

## Tokio: The Standard Runtime

Tokio is the de facto standard async runtime for Rust:

```rust
#[tokio::main]
async fn main() {
    println!("Running on Tokio");
}
```

### Tokio Features

- **Multi-threaded by default** - Uses work-stealing scheduler
- **Async I/O** - Efficient I/O multiplexing
- **Timers** - Efficient timer implementation
- **Task spawning** - Spawn tasks that run concurrently
- **Channels** - Communication between tasks
- **Blocking pool** - Separate thread pool for blocking operations

### Tokio Task Spawning

Spawn tasks that run concurrently:

```rust
#[tokio::main]
async fn main() {
    // Spawn a task
    let handle = tokio::spawn(async {
        println!("Task running");
        42
    });
    
    // Wait for the task to complete
    let result = handle.await.unwrap();
    println!("Result: {}", result);
}
```

### Tokio Timers

Efficient timer implementation:

```rust
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    sleep(Duration::from_secs(1)).await;
    println!("1 second has passed");
}
```

### Tokio I/O

Async I/O operations:

```rust
use tokio::fs;

#[tokio::main]
async fn main() {
    let contents = fs::read_to_string("file.txt").await.unwrap();
    println!("{}", contents);
}
```

## Other Runtimes

### Async-std

A runtime similar to Tokio but with a different design philosophy:

```rust
#[async_std::main]
async fn main() {
    println!("Running on async-std");
}
```

### Embassy

A runtime designed for embedded systems:

```rust
#[embassy_executor::main]
async fn main(spawner: Spawner) {
    spawner.spawn(my_task()).unwrap();
}
```

### Smol

A minimal runtime for simple async applications:

```rust
fn main() {
    smol::block_on(async {
        println!("Running on smol");
    })
}
```

## Choosing a Runtime

### Tokio

**Use Tokio when:**
- Building production applications
- Need comprehensive features (timers, I/O, channels)
- Want the most mature and well-tested runtime
- Need good performance and scalability

**Tokio is the recommended choice for most applications.**

### Async-std

**Use async-std when:**
- Want a runtime with a different design philosophy
- Prefer a smaller dependency footprint
- Need compatibility with async-std ecosystem

### Embassy

**Use Embassy when:**
- Building embedded systems
- Need a runtime optimized for resource-constrained environments
- Working with microcontrollers

### Smol

**Use smol when:**
- Building simple async applications
- Want a minimal runtime
- Need a lightweight dependency

## Runtime Configuration

### Tokio Configuration

Configure Tokio with macros:

```rust
// Single-threaded runtime
#[tokio::main(flavor = "current_thread")]
async fn main() {
    println!("Running on single thread");
}

// Multi-threaded runtime (default)
#[tokio::main]
async fn main() {
    println!("Running on multiple threads");
}

// Custom configuration
#[tokio::main(worker_threads = 4)]
async fn main() {
    println!("Running with 4 worker threads");
}
```

### Manual Runtime Creation

Create a runtime manually:

```rust
use tokio::runtime::Runtime;

fn main() {
    let rt = Runtime::new().unwrap();
    
    rt.block_on(async {
        println!("Running async code");
    });
}
```

## Blocking Operations

### The Problem

Blocking operations block the entire executor:

```rust
// ❌ This blocks all tasks
#[tokio::main]
async fn main() {
    std::thread::sleep(Duration::from_secs(1));  // Blocks!
}
```

### The Solution: Blocking Pool

Tokio provides a blocking pool for blocking operations:

```rust
// ✅ This runs in a separate thread pool
#[tokio::main]
async fn main() {
    tokio::task::block_in_place(|| {
        std::thread::sleep(Duration::from_secs(1));
    });
}
```

Or use `tokio::task::spawn_blocking`:

```rust
#[tokio::main]
async fn main() {
    let result = tokio::task::spawn_blocking(|| {
        // Blocking operation
        std::thread::sleep(Duration::from_secs(1));
        42
    }).await.unwrap();
    
    println!("Result: {}", result);
}
```

## Common Pitfalls

### ❌ Blocking the Runtime

```rust
// ❌ This blocks all tasks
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

### ❌ Mixing Runtimes

```rust
// ❌ Don't mix different runtimes
#[tokio::main]
async fn main() {
    // This might panic or behave unexpectedly
    smol::block_on(async {
        println!("Mixing runtimes");
    });
}
```

### ❌ Forgetting to Spawn Tasks

```rust
// ❌ This doesn't run concurrently
#[tokio::main]
async fn main() {
    task1().await;
    task2().await;  // Waits for task1 to complete
}

// ✅ Spawn tasks to run concurrently
#[tokio::main]
async fn main() {
    let (r1, r2) = tokio::join!(task1(), task2());
}
```

## Best Practices

1. **Use Tokio for production** - It's the most mature and feature-complete
2. **Avoid blocking operations** - Use async alternatives or spawn_blocking
3. **Use structured concurrency** - Use tokio::join! or tokio::select!
4. **Configure appropriately** - Choose single-threaded or multi-threaded based on needs
5. **Monitor performance** - Use profiling tools to identify bottlenecks
6. **Handle panics in tasks** - Spawned tasks that panic won't crash the runtime

## Related Topics

- [Futures and Async/Await](./futures-and-async.md) - Core async concepts
- [Async Patterns](./async-patterns.md) - Common patterns for async code
- [Concurrency Primitives](./concurrency-primitives.md) - Channels, Arc, Mutex
- [Async/Await Best Practices](../../best-practices/rust/async-concurrency.md) - Practical guidance
