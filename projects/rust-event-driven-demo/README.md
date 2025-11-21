# Rust Event-Driven Architecture Demo

A comprehensive demonstration of event-driven patterns in Rust using async/await and tokio channels.

## Architecture

This project demonstrates event-driven architecture with:

### 1. Event Definitions

Events are immutable data structures that represent something that happened:

```rust
pub struct UserCreatedEvent {
    pub user_id: u64,
    pub username: String,
    pub email: String,
}
```

### 2. Event Bus

The event bus is the central hub for publishing and subscribing to events:

```rust
let (bus, receiver) = EventBus::new();
bus.publish(UserCreatedEvent { ... })?;
```

### 3. Event Handlers

Handlers react to events asynchronously:

```rust
#[async_trait]
pub trait EventHandler: Send + Sync {
    async fn handle(&self, event: &dyn Any) -> Result<(), EventBusError>;
}
```

### 4. Async Processing

Events are processed asynchronously using tokio:

```rust
tokio::spawn(async move {
    while let Some(event) = receiver.recv().await {
        handler.handle(&*event).await?;
    }
});
```

## Running the Demo

```bash
# Run the main program
cargo run

# Run tests
cargo test

# Run with verbose output
RUST_LOG=debug cargo run
```

## Key Concepts

### Loose Coupling

Event-driven architecture decouples publishers from subscribers:

- Publishers don't know about subscribers
- Subscribers don't know about publishers
- Communication happens through events

### Asynchronous Processing

Events are processed asynchronously:

- Non-blocking event publishing
- Concurrent handler execution
- Graceful error handling

### Event Sourcing

Events can be stored for:

- Complete audit trail
- Event replay
- Time-travel debugging
- State reconstruction

### Pub/Sub Pattern

Multiple handlers can subscribe to the same event:

```rust
bus.publish(event)?;  // All handlers receive it
```

## Performance Considerations

### Throughput

- Unbounded channels: High throughput, unbounded memory
- Bounded channels: Backpressure, bounded memory
- Batch processing: Higher throughput for bulk events

### Latency

- Async handlers: Low latency, non-blocking
- Concurrent processing: Multiple events in parallel
- Event ordering: Maintained per channel

### Memory

- Event size: Keep events small
- Handler state: Minimize state per handler
- Channel capacity: Configure based on workload

## Scalability Patterns

### Horizontal Scaling

- Multiple event bus instances
- Distributed event streaming (Kafka, RabbitMQ)
- Event aggregation and routing

### Vertical Scaling

- Tokio task spawning
- Thread pools for CPU-bound work
- Async I/O for I/O-bound work

## Error Handling

The demo includes error handling for:

- Event publishing failures
- Handler execution errors
- Channel disconnection

```rust
pub enum EventBusError {
    SendError(String),
    HandlerError(String),
}
```

## Testing

The project includes async tests:

```bash
cargo test
```

Tests verify:
- Event publishing works
- Multiple events are processed
- Handlers receive events correctly

## Security Considerations

- Events should not contain sensitive data
- Handlers should validate event data
- Access control should be enforced at handler level
- Audit logging for sensitive events

## Further Reading

- [Tokio Documentation](https://tokio.rs/)
- [Async Rust Patterns](https://rust-lang.github.io/async-book/)
- [Event-Driven Architecture](https://martinfowler.com/articles/201701-event-driven.html)
- [Event Sourcing](https://martinfowler.com/eaaDev/EventSourcing.html)

## License

MIT
