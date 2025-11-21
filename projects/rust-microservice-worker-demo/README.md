# Rust Microservice Worker Demo

A comprehensive demonstration of async task processing patterns for microservices.

## Architecture

### Task Queue

Distributes work to workers:

```rust
let (queue, rx) = TaskQueue::new();
queue.submit(task)?;
```

### Worker

Processes tasks asynchronously:

```rust
let worker = Worker::new(processor, rx, tx_result);
tokio::spawn(worker.run());
```

### Result Collector

Collects results from workers:

```rust
let (tx_result, mut collector) = ResultCollector::new();
let result = collector.collect().await;
```

## Running the Demo

```bash
# Run the main program
cargo run

# Run tests
cargo test

# Run with output
cargo run 2>&1
```

## Key Concepts

### Async Processing

Non-blocking task processing:

```rust
#[async_trait]
pub trait TaskProcessor: Send + Sync {
    async fn process(&self, task: &Task) -> Result<String, WorkerError>;
}
```

### Task Distribution

Multiple workers can process tasks concurrently:

```rust
for _ in 0..num_workers {
    let worker = Worker::new(processor.clone(), rx.clone(), tx_result.clone());
    tokio::spawn(worker.run());
}
```

### Error Handling

Graceful error handling:

```rust
pub enum WorkerError {
    TaskFailed(String),
    WorkerShutdown,
}
```

### Backpressure

Bounded channels for flow control:

```rust
let (tx, rx) = mpsc::channel(100);  // Bounded
```

## Performance Considerations

### Throughput

- Unbounded channels: High throughput
- Multiple workers: Parallel processing
- Async I/O: Non-blocking operations

### Latency

- Task queue: Minimal latency
- Worker pool: Distributed load
- Result collection: Efficient aggregation

### Resource Usage

- Tokio tasks: Lightweight
- Channel buffers: Configurable
- Memory: Proportional to queue size

## Scalability Patterns

### Horizontal Scaling

Multiple worker instances:

```rust
for i in 0..num_workers {
    let worker = Worker::new(processor.clone(), rx.clone(), tx_result.clone());
    tokio::spawn(worker.run());
}
```

### Load Balancing

Distribute tasks across workers:

```rust
// Round-robin
let worker_index = task_id % num_workers;
queues[worker_index].submit(task)?;
```

### Monitoring

Track task metrics:

```rust
pub struct TaskMetrics {
    pub total_tasks: u64,
    pub successful_tasks: u64,
    pub failed_tasks: u64,
    pub average_latency: Duration,
}
```

## Error Handling

Robust error handling:

- Task failures don't crash workers
- Results include success/failure status
- Timeouts for stuck tasks
- Graceful shutdown

## Testing

The project includes async tests:

```bash
cargo test
```

Tests verify:
- Task processing works
- Queue submission works
- Result collection works
- Worker lifecycle works

## Further Reading

- [Tokio Documentation](https://tokio.rs/)
- [Async Rust Patterns](https://rust-lang.github.io/async-book/)
- [Message Queues](https://www.rabbitmq.com/)
- [Worker Pools](https://en.wikipedia.org/wiki/Thread_pool)

## License

MIT
