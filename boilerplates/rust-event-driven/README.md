# Event-Driven Application Boilerplate

An event-driven application demonstrating async event bus patterns with tokio.

## Features

- Event trait for polymorphic events
- Broadcast-based event bus
- Async event handlers
- Structured logging with tracing

## Building

```bash
cargo build --release
```

## Running

```bash
cargo run
```

## Key Patterns

1. **Event Trait**: Polymorphic event handling
2. **Broadcast Channel**: Efficient multi-subscriber event distribution
3. **Async Handlers**: Non-blocking event processing
4. **Arc Wrapping**: Shared event ownership

## Next Steps

- Add event persistence
- Implement event sourcing
- Add event filtering
- Add event replay capabilities
