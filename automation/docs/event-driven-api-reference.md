# Event-Driven Architecture API Reference

## Overview

This document provides complete API reference for the event-driven architecture components: EventBus, DomainEvent, and EventHandler traits.

## EventBus

The EventBus is the central dispatcher for domain events. It manages event publishing and subscription.

### Type Definition

```rust
pub struct EventBus {
    subscribers: Arc<RwLock<HashMap<TypeId, Vec<HandlerEntry>>>>,
    handler_errors: Arc<RwLock<Vec<(String, String)>>>,
}
```

### Methods

#### `new() -> Self`

Creates a new event bus.

**Returns**: A new EventBus instance

**Example**:
```rust
use crate::application::EventBus;

let bus = EventBus::new();
```

---

#### `subscribe<E>(&self, handler: Arc<dyn EventHandler>, metadata: HandlerMetadata)`

Subscribes a handler to events of a specific type with metadata.

**Type Parameters**:
- `E`: The event type to subscribe to (must be `'static`)

**Parameters**:
- `handler`: The event handler wrapped in Arc for thread safety
- `metadata`: Handler metadata (name, event type, priority)

**Example**:
```rust
use crate::application::{EventBus, EventHandler, HandlerMetadata};
use std::sync::Arc;

let bus = EventBus::new();
let handler = Arc::new(MyEventHandler::new());
let metadata = HandlerMetadata::new(
    "MyHandler".to_string(),
    "WorkspaceCreated".to_string(),
    0
);
bus.subscribe::<WorkspaceCreatedEvent>(handler, metadata);
```

---

#### `subscribe_simple<E>(&self, handler: Arc<dyn EventHandler>)`

Subscribes a handler to events of a specific type with default metadata.

**Type Parameters**:
- `E`: The event type to subscribe to (must be `'static`)

**Parameters**:
- `handler`: The event handler wrapped in Arc for thread safety

**Example**:
```rust
let bus = EventBus::new();
let handler = Arc::new(MyEventHandler::new());
bus.subscribe_simple::<WorkspaceCreatedEvent>(handler);
```

---

#### `publish<E>(&self, event: E) -> Result<(), EventBusError>`

Publishes an event to all registered subscribers of that event type.

**Type Parameters**:
- `E`: The event type to publish (must be `'static + Send + Sync`)

**Parameters**:
- `event`: The event to publish

**Returns**: 
- `Ok(())` if publishing succeeded (even if some handlers failed)
- `Err(EventBusError)` if publishing itself failed

**Example**:
```rust
let event = WorkspaceCreatedEvent {
    workspace_id: "ws-123".to_string(),
    name: "My Workspace".to_string(),
    timestamp: Utc::now(),
};

match bus.publish(event) {
    Ok(()) => println!("Event published successfully"),
    Err(e) => eprintln!("Failed to publish event: {}", e),
}
```

---

#### `unsubscribe<E>(&self) -> Result<(), EventBusError>`

Unsubscribes all handlers from an event type.

**Type Parameters**:
- `E`: The event type to unsubscribe from (must be `'static`)

**Returns**:
- `Ok(())` if unsubscription succeeded
- `Err(EventBusError)` if unsubscription failed

**Example**:
```rust
bus.unsubscribe::<WorkspaceCreatedEvent>()?;
```

---

#### `subscriber_count<E>(&self) -> usize`

Gets the number of subscribers for an event type.

**Type Parameters**:
- `E`: The event type to check (must be `'static`)

**Returns**: The number of subscribers registered for the event type

**Example**:
```rust
let count = bus.subscriber_count::<WorkspaceCreatedEvent>();
println!("Subscribers: {}", count);
```

---

#### `total_subscriber_count(&self) -> usize`

Gets the total number of subscribers across all event types.

**Returns**: The total number of subscribers registered in the bus

**Example**:
```rust
let total = bus.total_subscriber_count();
println!("Total subscribers: {}", total);
```

---

#### `subscribers<E>(&self) -> Vec<HandlerMetadata>`

Gets the list of handler metadata subscribed to an event type.

**Type Parameters**:
- `E`: The event type to query (must be `'static`)

**Returns**: A vector of HandlerMetadata for subscribers of the event type

**Example**:
```rust
let subscribers = bus.subscribers::<WorkspaceCreatedEvent>();
for metadata in subscribers {
    println!("Handler: {}, Priority: {}", metadata.name, metadata.priority);
}
```

---

#### `subscriber_names<E>(&self) -> Vec<String>`

Gets the list of handler names subscribed to an event type.

**Type Parameters**:
- `E`: The event type to query (must be `'static`)

**Returns**: A vector of handler names subscribed to the event type

**Example**:
```rust
let names = bus.subscriber_names::<WorkspaceCreatedEvent>();
for name in names {
    println!("Handler: {}", name);
}
```

---

#### `clear(&self)`

Clears all subscribers from the event bus.

**Example**:
```rust
bus.clear();
assert_eq!(bus.total_subscriber_count(), 0);
```

---

#### `get_handler_errors(&self) -> Vec<(String, String)>`

Gets the list of handler errors that have occurred.

**Returns**: A vector of (handler_name, error_reason) tuples

**Example**:
```rust
let errors = bus.get_handler_errors();
for (handler, reason) in errors {
    eprintln!("Handler {} failed: {}", handler, reason);
}
```

---

#### `clear_handler_errors(&self)`

Clears all recorded handler errors.

**Example**:
```rust
bus.clear_handler_errors();
```

---

#### `handler_error_count(&self) -> usize`

Gets the count of handler errors that have occurred.

**Returns**: The number of handler errors recorded

**Example**:
```rust
let count = bus.handler_error_count();
println!("Handler errors: {}", count);
```

---

#### `default() -> Self`

Creates a new event bus (same as `new()`).

**Returns**: A new EventBus instance

**Example**:
```rust
let bus = EventBus::default();
```

---

## DomainEvent Trait

The DomainEvent trait defines the interface for all domain events.

### Type Definition

```rust
pub trait DomainEvent: Send + Sync {
    fn event_type(&self) -> &'static str;
    fn timestamp(&self) -> DateTime<Utc>;
    fn aggregate_id(&self) -> &str;
    fn description(&self) -> String { ... }
}
```

### Methods

#### `event_type(&self) -> &'static str`

Gets the event type name.

**Returns**: A static string identifying the event type

**Example**:
```rust
impl DomainEvent for WorkspaceCreatedEvent {
    fn event_type(&self) -> &'static str {
        "WorkspaceCreated"
    }
    // ...
}
```

---

#### `timestamp(&self) -> DateTime<Utc>`

Gets the timestamp when the event occurred.

**Returns**: A DateTime<Utc> representing when the event occurred

**Example**:
```rust
impl DomainEvent for WorkspaceCreatedEvent {
    fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }
    // ...
}
```

---

#### `aggregate_id(&self) -> &str`

Gets the aggregate ID that this event is associated with.

**Returns**: A string reference to the aggregate ID

**Example**:
```rust
impl DomainEvent for WorkspaceCreatedEvent {
    fn aggregate_id(&self) -> &str {
        &self.workspace_id
    }
    // ...
}
```

---

#### `description(&self) -> String`

Gets a human-readable description of the event.

**Returns**: A string describing the event

**Default Implementation**:
```rust
fn description(&self) -> String {
    format!("{} at {}", self.event_type(), self.timestamp())
}
```

**Example**:
```rust
impl DomainEvent for WorkspaceCreatedEvent {
    fn description(&self) -> String {
        format!("Workspace '{}' created at {}", self.name, self.timestamp)
    }
    // ...
}
```

---

## EventHandler Trait

The EventHandler trait defines the interface for event handlers.

### Type Definition

```rust
pub trait EventHandler: Send + Sync {
    fn handle(&self, event: &dyn Any) -> Result<(), String>;
    fn name(&self) -> &str;
}
```

### Methods

#### `handle(&self, event: &dyn Any) -> Result<(), String>`

Handles an event.

**Parameters**:
- `event`: The event to handle (as a trait object)

**Returns**:
- `Ok(())` if the event was handled successfully
- `Err(String)` with an error message if handling failed

**Example**:
```rust
impl EventHandler for MyEventHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(workspace_event) = event.downcast_ref::<WorkspaceCreatedEvent>() {
            // Handle the event
            self.process_workspace_created(workspace_event)
                .map_err(|e| e.to_string())?;
            Ok(())
        } else {
            Err("Invalid event type".to_string())
        }
    }

    fn name(&self) -> &str {
        "MyEventHandler"
    }
}
```

---

#### `name(&self) -> &str`

Gets the name of this handler for logging purposes.

**Returns**: A string reference to the handler name

**Example**:
```rust
impl EventHandler for MyEventHandler {
    fn name(&self) -> &str {
        "MyEventHandler"
    }
    // ...
}
```

---

## HandlerMetadata

Metadata about a registered event handler.

### Type Definition

```rust
pub struct HandlerMetadata {
    pub name: String,
    pub event_type: String,
    pub priority: u32,
}
```

### Fields

- **name**: Name of the handler for identification and logging
- **event_type**: Event type this handler is subscribed to
- **priority**: Execution priority (higher values execute first)

### Methods

#### `new(name: String, event_type: String, priority: u32) -> Self`

Creates a new HandlerMetadata.

**Parameters**:
- `name`: Name of the handler
- `event_type`: Event type the handler subscribes to
- `priority`: Execution priority (default 0)

**Returns**: A new HandlerMetadata instance

**Example**:
```rust
let metadata = HandlerMetadata::new(
    "MyHandler".to_string(),
    "WorkspaceCreated".to_string(),
    1
);
```

---

#### `with_default_priority(name: String, event_type: String) -> Self`

Creates a new HandlerMetadata with default priority (0).

**Parameters**:
- `name`: Name of the handler
- `event_type`: Event type the handler subscribes to

**Returns**: A new HandlerMetadata instance with priority 0

**Example**:
```rust
let metadata = HandlerMetadata::with_default_priority(
    "MyHandler".to_string(),
    "WorkspaceCreated".to_string()
);
```

---

## EventBusError

Error type for event bus operations.

### Variants

#### `HandlerNotFound(String)`

Handler not found for event type.

**Example**:
```rust
EventBusError::HandlerNotFound("WorkspaceCreated".to_string())
```

---

#### `PublishError(String)`

Error publishing the event.

**Example**:
```rust
EventBusError::PublishError("Failed to publish event".to_string())
```

---

#### `SubscribeError(String)`

Error subscribing to events.

**Example**:
```rust
EventBusError::SubscribeError("Failed to subscribe".to_string())
```

---

#### `SubscriptionFailed(String)`

Subscription failed.

**Example**:
```rust
EventBusError::SubscriptionFailed("Handler already subscribed".to_string())
```

---

#### `InvalidEventType(String)`

Invalid event type.

**Example**:
```rust
EventBusError::InvalidEventType("Unknown event type".to_string())
```

---

#### `HandlerExecutionFailed { handler: String, reason: String }`

Handler execution failed.

**Fields**:
- `handler`: Name of the handler that failed
- `reason`: Reason for the failure

**Example**:
```rust
EventBusError::HandlerExecutionFailed {
    handler: "MyHandler".to_string(),
    reason: "Database connection failed".to_string(),
}
```

---

## Usage Examples

### Example 1: Basic Event Publishing

```rust
use crate::application::EventBus;
use crate::domain::events::WorkspaceCreatedEvent;
use chrono::Utc;

let bus = EventBus::new();

let event = WorkspaceCreatedEvent {
    workspace_id: "ws-123".to_string(),
    name: "My Workspace".to_string(),
    timestamp: Utc::now(),
};

bus.publish(event)?;
```

### Example 2: Handler Registration and Subscription

```rust
use crate::application::{EventBus, EventHandler, HandlerMetadata};
use std::sync::Arc;

let bus = EventBus::new();
let handler = Arc::new(MyEventHandler::new());
let metadata = HandlerMetadata::new(
    "MyHandler".to_string(),
    "WorkspaceCreated".to_string(),
    0
);

bus.subscribe::<WorkspaceCreatedEvent>(handler, metadata);
```

### Example 3: Querying Subscribers

```rust
let count = bus.subscriber_count::<WorkspaceCreatedEvent>();
let total = bus.total_subscriber_count();
let subscribers = bus.subscribers::<WorkspaceCreatedEvent>();
let names = bus.subscriber_names::<WorkspaceCreatedEvent>();
```

### Example 4: Error Handling

```rust
let errors = bus.get_handler_errors();
for (handler, reason) in errors {
    eprintln!("Handler {} failed: {}", handler, reason);
}

bus.clear_handler_errors();
```

### Example 5: Implementing a Custom Event Handler

```rust
use crate::application::EventHandler;
use crate::domain::events::WorkspaceCreatedEvent;
use std::any::Any;

pub struct MyEventHandler;

impl EventHandler for MyEventHandler {
    fn handle(&self, event: &dyn Any) -> Result<(), String> {
        if let Some(workspace_event) = event.downcast_ref::<WorkspaceCreatedEvent>() {
            println!("Workspace created: {}", workspace_event.name);
            Ok(())
        } else {
            Err("Invalid event type".to_string())
        }
    }

    fn name(&self) -> &str {
        "MyEventHandler"
    }
}
```

## Thread Safety

All EventBus operations are thread-safe:
- EventBus can be shared across threads using Arc
- All operations are protected by RwLock
- Handlers must implement Send + Sync

**Example**:
```rust
use std::sync::Arc;
use std::thread;

let bus = Arc::new(EventBus::new());

let bus_clone = bus.clone();
thread::spawn(move || {
    let event = WorkspaceCreatedEvent { ... };
    bus_clone.publish(event).ok();
});
```

## Performance Considerations

### Handler Execution Order

Handlers are executed in priority order (highest priority first):

```rust
// Handler with priority 2 executes first
let metadata1 = HandlerMetadata::new("Handler1".to_string(), "Event".to_string(), 2);

// Handler with priority 1 executes second
let metadata2 = HandlerMetadata::new("Handler2".to_string(), "Event".to_string(), 1);

// Handler with priority 0 executes last
let metadata3 = HandlerMetadata::new("Handler3".to_string(), "Event".to_string(), 0);
```

### Error Isolation

Handler errors are isolated and don't affect other handlers:

```rust
// If Handler1 fails, Handler2 still executes
bus.publish(event)?;

// Check for errors
let errors = bus.get_handler_errors();
```

## See Also

- [Event-Driven Architecture Guide](./event-driven-architecture.md) - Overview and concepts
- [Event Handler Implementation Guide](./event-handler-implementation-guide.md) - Handler implementation
- [Event Pub/Sub Patterns Guide](./event-pubsub-patterns.md) - Pub/Sub patterns
- [Command Bus Architecture Guide](./command-bus-guide.md) - Command pattern documentation
