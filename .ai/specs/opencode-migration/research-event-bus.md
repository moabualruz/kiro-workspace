# OpenCode Event Bus - Implementation Reference

## Summary

OpenCode implements a **type-safe, instance-scoped event bus system** using:
- Zod-based runtime validation
- Per-instance scoping via `Instance.state()`
- Async publish pattern (returns `Promise<void[]>`)
- 35+ distinct event types

## Core API (Rust Translation)

```rust
// Event definition (compile-time type safety in Rust)
pub trait BusEvent: Serialize + DeserializeOwned + Send + Sync + 'static {
    const TYPE: &'static str;
}

// Bus implementation
pub struct Bus {
    subscribers: DashMap<String, Vec<Sender<Box<dyn Any + Send>>>>,
}

impl Bus {
    pub async fn publish<E: BusEvent>(&self, event: E) -> Result<(), BusError>;
    pub fn subscribe<E: BusEvent>(&self, callback: impl Fn(E) + Send + 'static) -> Unsubscribe;
    pub fn subscribe_all(&self, callback: impl Fn(Box<dyn Any>) + Send + 'static) -> Unsubscribe;
}
```

## Event Categories

### Session Events
- `session.created` - New session initialized
- `session.updated` - Session state modified
- `session.deleted` - Session removed
- `session.error` - Error occurred
- `session.status` - Status changed
- `session.idle` - Session became idle

### Message Events  
- `message.updated` - Message content changed
- `message.part.updated` - Part changed (streaming with delta)
- `message.part.removed` - Part deleted

### Tool Events
- `tool.started` - Tool execution began
- `tool.completed` - Tool finished successfully
- `tool.error` - Tool failed

### Permission Events
- `permission.requested` - Permission needed
- `permission.granted` - Permission allowed
- `permission.denied` - Permission rejected

## Key Patterns

### Delta Streaming
```typescript
// OpenCode pattern for real-time updates
Bus.publish(MessageV2.Event.PartUpdated, {
  part: { type: "text", ... },
  delta: { type: "text", text: "new chunk" }  // Incremental update
})
```

### Instance Scoping
```typescript
// Per-instance subscriptions with auto-cleanup
const state = Instance.state(
  () => ({ subscriptions: new Map() }),
  async (entry) => { /* cleanup on disposal */ }
)
```

## Rust Implementation Approach

Use `tokio::sync::broadcast` for pub/sub:
```rust
use tokio::sync::broadcast;

pub struct EventBus {
    sender: broadcast::Sender<SessionEvent>,
}

impl EventBus {
    pub fn new() -> Self {
        let (sender, _) = broadcast::channel(1024);
        Self { sender }
    }
    
    pub fn publish(&self, event: SessionEvent) {
        let _ = self.sender.send(event);
    }
    
    pub fn subscribe(&self) -> broadcast::Receiver<SessionEvent> {
        self.sender.subscribe()
    }
}
```

## Files to Create

1. `ricecoder-sessions/src/bus/mod.rs` - Core bus implementation
2. `ricecoder-sessions/src/bus/events.rs` - Event type definitions
3. `ricecoder-sessions/src/bus/subscriber.rs` - Subscription management
