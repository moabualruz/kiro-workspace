# Event-Driven Architecture in Rust

## Overview

Event-driven architecture decouples components by having them communicate through events rather than direct calls. This enables loosely-coupled, scalable systems where components can be added, removed, or modified independently.

Rust's async/await and channel primitives make event-driven architectures natural and efficient.

## Key Concepts

### Events

Events represent something that happened in the system. They carry data about what occurred.

```rust
#[derive(Clone, Debug)]
pub enum Event {
    UserCreated { user_id: UserId, email: String },
    UserDeleted { user_id: UserId },
    OrderPlaced { order_id: OrderId, user_id: UserId },
    OrderShipped { order_id: OrderId },
}
```

### Event Handlers

Event handlers react to events. They implement business logic triggered by events.

```rust
#[async_trait]
pub trait EventHandler: Send + Sync {
    async fn handle(&self, event: Event) -> Result<()>;
}

pub struct EmailNotificationHandler;

#[async_trait]
impl EventHandler for EmailNotificationHandler {
    async fn handle(&self, event: Event) -> Result<()> {
        match event {
            Event::UserCreated { email, .. } => {
                send_welcome_email(&email).await?;
            }
            _ => {}
        }
        Ok(())
    }
}
```

### Event Bus

The event bus is the central hub that receives events and dispatches them to handlers.

```rust
pub struct EventBus {
    handlers: Vec<Arc<dyn EventHandler>>,
}

impl EventBus {
    pub fn new() -> Self {
        EventBus {
            handlers: Vec::new(),
        }
    }

    pub fn subscribe(&mut self, handler: Arc<dyn EventHandler>) {
        self.handlers.push(handler);
    }

    pub async fn publish(&self, event: Event) -> Result<()> {
        for handler in &self.handlers {
            handler.handle(event.clone()).await?;
        }
        Ok(())
    }
}
```

### Pub/Sub Pattern

Publish-Subscribe decouples publishers from subscribers using channels.

```rust
use tokio::sync::broadcast;

pub struct PubSub {
    tx: broadcast::Sender<Event>,
}

impl PubSub {
    pub fn new(capacity: usize) -> Self {
        let (tx, _) = broadcast::channel(capacity);
        PubSub { tx }
    }

    pub fn publish(&self, event: Event) -> Result<(), broadcast::error::SendError<Event>> {
        self.tx.send(event)?;
        Ok(())
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.tx.subscribe()
    }
}
```

## Patterns and Examples

### Pattern 1: Simple Event Bus

A basic event bus that dispatches events to registered handlers.

```rust
use std::sync::Arc;
use async_trait::async_trait;

#[derive(Clone, Debug)]
pub enum Event {
    UserCreated { user_id: u64 },
    UserDeleted { user_id: u64 },
}

#[async_trait]
pub trait EventHandler: Send + Sync {
    async fn handle(&self, event: Event) -> Result<()>;
}

pub struct EventBus {
    handlers: Vec<Arc<dyn EventHandler>>,
}

impl EventBus {
    pub fn new() -> Self {
        EventBus {
            handlers: Vec::new(),
        }
    }

    pub fn subscribe(&mut self, handler: Arc<dyn EventHandler>) {
        self.handlers.push(handler);
    }

    pub async fn publish(&self, event: Event) -> Result<()> {
        let futures: Vec<_> = self.handlers
            .iter()
            .map(|h| h.handle(event.clone()))
            .collect();
        
        futures::future::try_join_all(futures).await?;
        Ok(())
    }
}

// Usage
#[tokio::main]
async fn main() -> Result<()> {
    let mut bus = EventBus::new();
    bus.subscribe(Arc::new(LogHandler));
    bus.subscribe(Arc::new(MetricsHandler));
    
    bus.publish(Event::UserCreated { user_id: 1 }).await?;
    Ok(())
}
```

### Pattern 2: Broadcast Pub/Sub

Multiple subscribers receive the same events using broadcast channels.

```rust
use tokio::sync::broadcast;

#[derive(Clone, Debug)]
pub enum Event {
    UserCreated { user_id: u64 },
    UserDeleted { user_id: u64 },
}

pub struct PubSub {
    tx: broadcast::Sender<Event>,
}

impl PubSub {
    pub fn new(capacity: usize) -> Self {
        let (tx, _) = broadcast::channel(capacity);
        PubSub { tx }
    }

    pub fn publish(&self, event: Event) -> Result<(), broadcast::error::SendError<Event>> {
        self.tx.send(event)?;
        Ok(())
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.tx.subscribe()
    }
}

// Usage
#[tokio::main]
async fn main() -> Result<()> {
    let pubsub = Arc::new(PubSub::new(100));

    // Subscriber 1
    let pubsub1 = pubsub.clone();
    tokio::spawn(async move {
        let mut rx = pubsub1.subscribe();
        while let Ok(event) = rx.recv().await {
            println!("Subscriber 1: {:?}", event);
        }
    });

    // Subscriber 2
    let pubsub2 = pubsub.clone();
    tokio::spawn(async move {
        let mut rx = pubsub2.subscribe();
        while let Ok(event) = rx.recv().await {
            println!("Subscriber 2: {:?}", event);
        }
    });

    // Publisher
    pubsub.publish(Event::UserCreated { user_id: 1 })?;
    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    Ok(())
}
```

### Pattern 3: Event Sourcing

Store all events and rebuild state from event history.

```rust
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub enum Event {
    UserCreated { user_id: u64, name: String },
    UserNameChanged { user_id: u64, new_name: String },
    UserDeleted { user_id: u64 },
}

pub struct EventStore {
    events: Vec<Event>,
}

impl EventStore {
    pub fn new() -> Self {
        EventStore {
            events: Vec::new(),
        }
    }

    pub fn append(&mut self, event: Event) {
        self.events.push(event);
    }

    pub fn get_events(&self) -> &[Event] {
        &self.events
    }

    pub fn rebuild_state(&self) -> HashMap<u64, String> {
        let mut users = HashMap::new();

        for event in &self.events {
            match event {
                Event::UserCreated { user_id, name } => {
                    users.insert(*user_id, name.clone());
                }
                Event::UserNameChanged { user_id, new_name } => {
                    users.insert(*user_id, new_name.clone());
                }
                Event::UserDeleted { user_id } => {
                    users.remove(user_id);
                }
            }
        }

        users
    }
}

// Usage
let mut store = EventStore::new();
store.append(Event::UserCreated { user_id: 1, name: "Alice".to_string() });
store.append(Event::UserNameChanged { user_id: 1, new_name: "Alicia".to_string() });

let state = store.rebuild_state();
assert_eq!(state.get(&1), Some(&"Alicia".to_string()));
```

### Pattern 4: Async Event Handlers with Tokio

Handle events asynchronously with proper error handling.

```rust
use tokio::sync::mpsc;

#[derive(Clone, Debug)]
pub enum Event {
    DataReceived { data: Vec<u8> },
    ProcessingComplete { result: String },
}

pub struct AsyncEventHandler {
    tx: mpsc::Sender<Event>,
}

impl AsyncEventHandler {
    pub fn new(tx: mpsc::Sender<Event>) -> Self {
        AsyncEventHandler { tx }
    }

    pub async fn handle(&self, event: Event) -> Result<()> {
        match event {
            Event::DataReceived { data } => {
                // Simulate async processing
                let result = process_data(&data).await?;
                self.tx.send(Event::ProcessingComplete { result }).await?;
            }
            Event::ProcessingComplete { result } => {
                println!("Processing complete: {}", result);
            }
        }
        Ok(())
    }
}

async fn process_data(data: &[u8]) -> Result<String> {
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
    Ok(format!("Processed {} bytes", data.len()))
}

// Usage
#[tokio::main]
async fn main() -> Result<()> {
    let (tx, mut rx) = mpsc::channel(100);
    let handler = AsyncEventHandler::new(tx.clone());

    // Event processing task
    tokio::spawn(async move {
        while let Some(event) = rx.recv().await {
            if let Err(e) = handler.handle(event).await {
                eprintln!("Error handling event: {}", e);
            }
        }
    });

    // Send event
    tx.send(Event::DataReceived { data: vec![1, 2, 3] }).await?;
    tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
    Ok(())
}
```

### Pattern 5: Event Ordering and Idempotency

Ensure events are processed in order and idempotently.

```rust
use std::collections::HashSet;

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct EventId(u64);

#[derive(Clone, Debug)]
pub struct OrderedEvent {
    pub id: EventId,
    pub sequence: u64,
    pub data: String,
}

pub struct OrderedEventHandler {
    processed: HashSet<EventId>,
    last_sequence: u64,
}

impl OrderedEventHandler {
    pub fn new() -> Self {
        OrderedEventHandler {
            processed: HashSet::new(),
            last_sequence: 0,
        }
    }

    pub async fn handle(&mut self, event: OrderedEvent) -> Result<()> {
        // Check idempotency
        if self.processed.contains(&event.id) {
            return Ok(()); // Already processed
        }

        // Check ordering
        if event.sequence <= self.last_sequence {
            return Err("Out of order event".into());
        }

        // Process event
        println!("Processing: {}", event.data);

        // Mark as processed
        self.processed.insert(event.id);
        self.last_sequence = event.sequence;

        Ok(())
    }
}

// Usage
let mut handler = OrderedEventHandler::new();
handler.handle(OrderedEvent {
    id: EventId(1),
    sequence: 1,
    data: "First event".to_string(),
}).await?;

// Duplicate - will be ignored
handler.handle(OrderedEvent {
    id: EventId(1),
    sequence: 1,
    data: "First event".to_string(),
}).await?;
```

## Best Practices

### 1. Keep Events Immutable

Events represent facts about the past and should never change.

```rust
// ✅ Immutable event
#[derive(Clone, Debug)]
pub struct UserCreatedEvent {
    pub user_id: UserId,
    pub email: String,
    pub created_at: DateTime<Utc>,
}

// ❌ Mutable event (wrong)
pub struct UserCreatedEvent {
    pub user_id: UserId,
    pub email: String,
    pub mut created_at: DateTime<Utc>,
}
```

### 2. Use Versioning for Event Evolution

Version events to handle schema changes gracefully.

```rust
#[derive(Clone, Debug)]
pub enum UserCreatedEvent {
    V1 {
        user_id: UserId,
        email: String,
    },
    V2 {
        user_id: UserId,
        email: String,
        name: String,
    },
}

impl UserCreatedEvent {
    pub fn upgrade_to_v2(self) -> UserCreatedEvent {
        match self {
            UserCreatedEvent::V1 { user_id, email } => {
                UserCreatedEvent::V2 {
                    user_id,
                    email,
                    name: "Unknown".to_string(),
                }
            }
            v2 => v2,
        }
    }
}
```

### 3. Handle Errors Gracefully

Don't let handler errors crash the event bus.

```rust
pub async fn publish(&self, event: Event) -> Result<()> {
    for handler in &self.handlers {
        match handler.handle(event.clone()).await {
            Ok(()) => {}
            Err(e) => {
                eprintln!("Handler error: {}", e);
                // Continue processing other handlers
            }
        }
    }
    Ok(())
}
```

### 4. Use Async/Await for Concurrency

Leverage tokio for efficient concurrent event handling.

```rust
// ✅ Concurrent handler execution
pub async fn publish(&self, event: Event) -> Result<()> {
    let futures: Vec<_> = self.handlers
        .iter()
        .map(|h| h.handle(event.clone()))
        .collect();
    
    futures::future::try_join_all(futures).await?;
    Ok(())
}

// ❌ Sequential (slow)
pub async fn publish(&self, event: Event) -> Result<()> {
    for handler in &self.handlers {
        handler.handle(event.clone()).await?;
    }
    Ok(())
}
```

### 5. Document Event Contracts

Make event schemas explicit and well-documented.

```rust
/// User created event
///
/// Emitted when a new user is created in the system.
///
/// # Fields
///
/// * `user_id` - Unique identifier for the user
/// * `email` - User's email address
/// * `created_at` - Timestamp of creation
#[derive(Clone, Debug)]
pub struct UserCreatedEvent {
    pub user_id: UserId,
    pub email: String,
    pub created_at: DateTime<Utc>,
}
```

## Common Pitfalls

### Pitfall 1: Tight Coupling Through Events

Don't include implementation details in events.

```rust
// ❌ Tightly coupled
pub enum Event {
    UserCreated {
        user_id: UserId,
        database_connection: DbConnection, // Implementation detail!
    },
}

// ✅ Loosely coupled
pub enum Event {
    UserCreated {
        user_id: UserId,
        email: String,
    },
}
```

### Pitfall 2: Ignoring Event Ordering

Don't assume events arrive in order without explicit handling.

```rust
// ❌ Assumes ordering
pub async fn handle(&self, event: Event) -> Result<()> {
    // May fail if events arrive out of order
    self.state.apply(event);
    Ok(())
}

// ✅ Explicit ordering
pub async fn handle(&mut self, event: OrderedEvent) -> Result<()> {
    if event.sequence <= self.last_sequence {
        return Err("Out of order".into());
    }
    self.state.apply(event);
    self.last_sequence = event.sequence;
    Ok(())
}
```

### Pitfall 3: Blocking in Event Handlers

Don't block in async event handlers.

```rust
// ❌ Blocking
pub async fn handle(&self, event: Event) -> Result<()> {
    std::thread::sleep(Duration::from_secs(1)); // Blocks executor!
    Ok(())
}

// ✅ Async
pub async fn handle(&self, event: Event) -> Result<()> {
    tokio::time::sleep(Duration::from_secs(1)).await;
    Ok(())
}
```

### Pitfall 4: Losing Events

Don't discard events without persistence.

```rust
// ❌ Events lost on crash
pub async fn publish(&self, event: Event) -> Result<()> {
    for handler in &self.handlers {
        handler.handle(event.clone()).await?;
    }
    Ok(())
}

// ✅ Persist before processing
pub async fn publish(&self, event: Event) -> Result<()> {
    self.store.append(event.clone()).await?;
    for handler in &self.handlers {
        handler.handle(event.clone()).await?;
    }
    Ok(())
}
```

## Related Topics

- [Async/Await and Concurrency](../../best-practices/rust/async-concurrency.md)
- [Async Rust Knowledge Base](../../knowledge-base/rust/async-rust/)
- [CLI Architecture Patterns](./cli-architecture-patterns.md)
- [State Machines](./state-machines.md)

## Summary

Event-driven architecture in Rust provides:

- **Loose Coupling**: Components communicate through events, not direct calls
- **Scalability**: Easy to add new handlers without modifying existing code
- **Async Efficiency**: Tokio enables efficient concurrent event processing
- **Flexibility**: Events can be processed synchronously or asynchronously
- **Auditability**: Event history provides complete audit trail

Use event-driven architecture when you need loose coupling, scalability, or an audit trail of system changes.

