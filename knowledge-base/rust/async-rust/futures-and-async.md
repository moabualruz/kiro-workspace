# Futures and Async/Await in Rust

## Overview

Futures are the foundation of asynchronous programming in Rust. A future represents a value that may not be available yet but will be computed asynchronously. This document explains how futures work, how async/await syntax simplifies working with them, and the fundamental concepts needed to write efficient asynchronous code.

## Key Concepts

- **Future**: A trait representing an asynchronous computation that may not be complete
- **Async/Await**: Syntactic sugar for working with futures
- **Poll**: The mechanism by which futures are driven to completion
- **Waker**: A handle to notify the executor that a future is ready to progress
- **Lazy Evaluation**: Futures don't execute until polled by an executor
- **Pinning**: A mechanism to ensure futures can be safely moved in memory

## Futures: The Foundation

### What is a Future?

A future is a trait that represents a value that will be available at some point in the future:

```rust
pub trait Future {
    type Output;
    
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}

pub enum Poll<T> {
    Ready(T),
    Pending,
}
```

When you call `poll()` on a future:
- It returns `Poll::Ready(value)` if the computation is complete
- It returns `Poll::Pending` if the computation is not yet ready
- The future registers a waker so the executor knows when to poll again

### Why Futures Are Lazy

Futures don't execute until polled. This is a key design principle:

```rust
// ❌ This doesn't execute anything yet
let future = async {
    println!("This hasn't printed yet");
    42
};

// ✅ This actually executes the future
let result = future.await;  // Now it prints and returns 42
```

This laziness enables:
- Composing futures without executing them
- Cancelling futures before they complete
- Efficient resource usage

## Async/Await Syntax

### Basic Async Functions

Async functions return futures:

```rust
// This function returns a Future<Output = i32>
async fn fetch_data() -> i32 {
    42
}

// Equivalent to:
fn fetch_data() -> impl Future<Output = i32> {
    async {
        42
    }
}
```

### Awaiting Futures

The `.await` keyword suspends execution until a future completes:

```rust
async fn main() {
    let result = fetch_data().await;  // Suspend until fetch_data completes
    println!("Result: {}", result);
}
```

### Combining Multiple Futures

You can await multiple futures sequentially:

```rust
async fn sequential() {
    let a = fetch_data().await;
    let b = fetch_data().await;
    println!("a: {}, b: {}", a, b);
}
```

Or concurrently using `tokio::join!`:

```rust
async fn concurrent() {
    let (a, b) = tokio::join!(
        fetch_data(),
        fetch_data()
    );
    println!("a: {}, b: {}", a, b);
}
```

## Pinning and Self-Referential Futures

### Why Pinning Matters

Some futures contain self-referential data (references to other fields in the same struct). These futures cannot be safely moved in memory:

```rust
// ❌ This is problematic - the future contains a reference to its own data
async fn problematic() {
    let data = vec![1, 2, 3];
    let reference = &data;  // Reference to data
    // If the future is moved, reference becomes invalid
}
```

Pinning ensures futures stay in memory:

```rust
// ✅ Pin prevents moving the future
let future = Box::pin(async {
    let data = vec![1, 2, 3];
    let reference = &data;
    // Safe because the future is pinned
});
```

### Pin in Practice

Most of the time, you don't need to think about pinning:

```rust
// ✅ Tokio handles pinning for you
tokio::spawn(async {
    // Your async code here
});

// ✅ Awaiting handles pinning automatically
let result = some_future.await;
```

## Wakers and Notification

### How Wakers Work

When a future returns `Poll::Pending`, it must register a waker so the executor knows when to poll again:

```rust
impl Future for MyFuture {
    type Output = i32;
    
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.is_ready() {
            Poll::Ready(self.value)
        } else {
            // Register the waker so we're notified when ready
            self.register_waker(cx.waker().clone());
            Poll::Pending
        }
    }
}
```

### Waker Notification

When the underlying operation completes, it calls the waker:

```rust
// In the background operation
waker.wake();  // Tells the executor to poll the future again
```

## Async Blocks

Async blocks create futures inline:

```rust
let future = async {
    let x = 1;
    let y = 2;
    x + y
};

let result = future.await;  // result = 3
```

Async blocks can capture variables:

```rust
let data = vec![1, 2, 3];
let future = async {
    data.len()  // Captures data
};
```

## Error Handling in Futures

Futures can return `Result`:

```rust
async fn may_fail() -> Result<i32, String> {
    if some_condition {
        Ok(42)
    } else {
        Err("Something went wrong".to_string())
    }
}

// Using ?
async fn caller() -> Result<i32, String> {
    let result = may_fail().await?;
    Ok(result + 1)
}
```

## Common Pitfalls

### ❌ Forgetting to Await

```rust
// ❌ This doesn't execute the future
async fn bad() {
    let future = fetch_data();  // Returns a future, doesn't execute
    // future is never awaited
}

// ✅ This executes the future
async fn good() {
    let result = fetch_data().await;  // Executes and gets the result
}
```

### ❌ Holding References Across Await Points

```rust
// ❌ This doesn't compile - reference doesn't live across await
async fn bad() {
    let data = vec![1, 2, 3];
    let reference = &data;
    some_future().await;  // reference might be invalid here
    println!("{:?}", reference);
}

// ✅ Drop the reference before awaiting
async fn good() {
    let data = vec![1, 2, 3];
    {
        let reference = &data;
        println!("{:?}", reference);
    }  // reference dropped here
    some_future().await;
}
```

### ❌ Blocking in Async Code

```rust
// ❌ This blocks the entire executor
async fn bad() {
    std::thread::sleep(Duration::from_secs(1));  // Blocks!
}

// ✅ Use async sleep
async fn good() {
    tokio::time::sleep(Duration::from_secs(1)).await;
}
```

## Best Practices

1. **Always await futures** - Forgetting `.await` is a common mistake
2. **Use async/await syntax** - It's clearer than manual Future implementations
3. **Avoid blocking operations** - Use async alternatives (tokio::time::sleep, etc.)
4. **Keep futures small** - Smaller futures are easier to reason about
5. **Use structured concurrency** - Use tokio::join! or tokio::select! for multiple futures
6. **Handle errors properly** - Use Result and the ? operator

## Related Topics

- [Executors and Runtimes](./executors-and-runtimes.md) - How futures are executed
- [Async Patterns](./async-patterns.md) - Common patterns for async code
- [Concurrency Primitives](./concurrency-primitives.md) - Channels, Arc, Mutex
- [Async/Await Best Practices](../../best-practices/rust/async-concurrency.md) - Practical guidance
