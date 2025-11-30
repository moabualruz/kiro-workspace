# Design: M3.F12 - Event-Driven Architecture

## Overview

Feature F12 implements event-driven patterns for loose coupling between components in the automation system. This design enables asynchronous communication between system components through a central event bus, allowing publishers and subscribers to operate independently without direct dependencies.

**Design Rationale**: Event-driven architecture improves system maintainability by reducing coupling, enables better scalability through asynchronous processing, and provides a foundation for audit trails and event sourcing patterns.

## Architecture

### High-Level Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      Event Bus (Central)                     │
│  - Manages event publishing and subscription                 │
│  - Routes events to registered handlers                      │
│  - Handles error propagation and logging                     │
└─────────────────────────────────────────────────────────────┘
         ▲                                          ▲
         │ publishes                                │ publishes
         │                                          │
    ┌────────────┐                          ┌──────────────┐
    │ Publisher  │                          │  Publisher   │
    │ Component  │                          │  Component   │
    └────────────┘                          └──────────────┘
         │                                          │
         │ subscribes                               │ subscribes
         ▼                                          ▼
    ┌────────────┐                          ┌──────────────┐
    │ Subscriber │                          │  Subscriber  │
    │ Handler    │                          │  Handler     │
    └────────────┘                          └──────────────┘
```

### Event Flow Analysis

This section addresses **Requirement F12-1** by systematically analyzing and documenting all event flows in the system.

**Event Categories**:

1. **Domain Events**: Represent significant business occurrences (e.g., `UserCreated`, `ProjectCompleted`)
   - Source: Domain layer components
   - Scope: Business domain specific
   - Persistence: May be event-sourced

2. **System Events**: Represent infrastructure or system-level occurrences (e.g., `SystemStarted`, `ConfigurationChanged`)
   - Source: Infrastructure layer components
   - Scope: System-wide
   - Persistence: Typically transient

3. **Integration Events**: Represent external system interactions (e.g., `ExternalServiceCalled`, `WebhookReceived`)
   - Source: Integration layer components
   - Scope: Cross-system
   - Persistence: May require audit trail

**Event Flow Patterns**:

- **Direct Flow**: Publisher → Event Bus → Subscriber (synchronous or asynchronous)
- **Chained Flow**: Event triggers handler that publishes new event (event chains)
- **Broadcast Flow**: Single event to multiple subscribers (fan-out pattern)
- **Filtered Flow**: Subscribers filter events by type, source, or payload criteria

### Event Bus Implementation

**Core Responsibilities**:

1. **Event Registration**: Track event types and their handlers
2. **Event Publishing**: Accept events from publishers and route to subscribers
3. **Handler Invocation**: Execute registered handlers for published events
4. **Error Handling**: Catch and log handler errors without stopping other handlers
5. **Subscription Management**: Allow dynamic registration/unregistration of handlers

**Design Decisions**:

- **Synchronous Dispatch**: Initial implementation uses synchronous handler invocation for simplicity and predictability
  - *Rationale*: Easier to test, debug, and reason about; can be extended to async later
  - *Trade-off*: Blocking handlers may impact performance; mitigated by keeping handlers lightweight

- **In-Memory Storage**: Event handlers stored in memory (HashMap/BTreeMap)
  - *Rationale*: Fast lookup, simple implementation, suitable for single-process system
  - *Trade-off*: Handlers lost on restart; acceptable for current scope

- **Type-Based Routing**: Events routed by type (string identifier)
  - *Rationale*: Flexible, allows dynamic handler registration, supports reflection
  - *Trade-off*: Less type-safe than generic routing; mitigated by strong event type definitions

### Event Handlers

**Handler Lifecycle**:

1. **Registration**: Handler registered with event bus for specific event type
2. **Subscription**: Handler added to subscriber list for that event type
3. **Invocation**: Handler called when matching event is published
4. **Error Handling**: Errors caught and logged; other handlers continue
5. **Unregistration**: Handler removed from subscriber list (optional)

**Handler Responsibilities**:

- Process event data
- Execute business logic
- Handle errors gracefully
- Log relevant information
- Optionally publish new events

**Error Handling Strategy**:

- Each handler wrapped in try-catch
- Errors logged with context (event type, handler name, error details)
- Failed handler does not prevent other handlers from executing
- Handler errors do not propagate to publisher

### Pub/Sub Patterns

**Publisher Pattern**:

```rust
// Publisher emits event without knowing subscribers
event_bus.publish(UserCreatedEvent {
    user_id: "123",
    email: "user@example.com",
    timestamp: now(),
});
```

**Subscriber Pattern**:

```rust
// Subscriber registers for event type
event_bus.subscribe("UserCreated", |event| {
    // Process event
    send_welcome_email(&event.email);
});
```

**Loose Coupling Benefits**:

- Publishers don't need to know about subscribers
- Subscribers can be added/removed without modifying publishers
- New subscribers can be added at runtime
- Components can be tested in isolation

## Components and Interfaces

### Event Bus Component

**Responsibility**: Central event dispatcher and subscription manager

**Interface**:

```rust
pub trait EventBus {
    /// Publish an event to all registered subscribers
    fn publish(&self, event: Event) -> Result<(), EventBusError>;
    
    /// Subscribe a handler to an event type
    fn subscribe<F>(&mut self, event_type: &str, handler: F) -> Result<(), EventBusError>
    where
        F: Fn(&Event) + 'static;
    
    /// Unsubscribe a handler from an event type
    fn unsubscribe(&mut self, event_type: &str) -> Result<(), EventBusError>;
    
    /// Get list of subscribed handlers for an event type
    fn subscribers(&self, event_type: &str) -> Vec<String>;
}
```

**Implementation Considerations**:

- Thread-safe access (use Arc<Mutex<>> or similar)
- Efficient handler lookup (HashMap by event type)
- Clear error types for different failure modes

### Event Component

**Responsibility**: Represent an event with metadata and payload

**Structure**:

```rust
pub struct Event {
    pub event_type: String,      // e.g., "UserCreated"
    pub source: String,          // e.g., "user_service"
    pub timestamp: DateTime,     // When event occurred
    pub payload: serde_json::Value, // Event-specific data
    pub correlation_id: String,  // For tracing event chains
}
```

**Event Type Definitions**:

- Define specific event types as enums or structs
- Include validation for event data
- Document event schema and payload structure

### Handler Component

**Responsibility**: Process events when published

**Interface**:

```rust
pub trait EventHandler {
    fn handle(&self, event: &Event) -> Result<(), HandlerError>;
    fn event_type(&self) -> &str;
    fn name(&self) -> &str;
}
```

**Handler Characteristics**:

- Stateless or minimal state
- Idempotent (safe to call multiple times)
- Error handling without propagation
- Logging for observability

### Publisher Component

**Responsibility**: Emit events to the event bus

**Pattern**:

- Any component can be a publisher
- Publishes events through event bus interface
- Does not depend on subscribers
- Handles publish errors appropriately

### Subscriber Component

**Responsibility**: Listen for and process events

**Pattern**:

- Registers with event bus at startup
- Implements event handler logic
- Handles errors gracefully
- May publish new events (event chains)

## Data Models

### Event Structure

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub id: String,                    // Unique event ID
    pub event_type: String,            // Type identifier
    pub source: String,                // Component that emitted
    pub timestamp: DateTime<Utc>,      // When it occurred
    pub correlation_id: String,        // For tracing chains
    pub payload: serde_json::Value,    // Event-specific data
    pub metadata: HashMap<String, String>, // Additional context
}
```

### Event Type Registry

```rust
pub struct EventTypeRegistry {
    types: HashMap<String, EventSchema>,
}

pub struct EventSchema {
    pub name: String,
    pub description: String,
    pub payload_schema: serde_json::Schema,
    pub version: u32,
}
```

### Handler Registry

```rust
pub struct HandlerRegistry {
    handlers: HashMap<String, Vec<HandlerMetadata>>,
}

pub struct HandlerMetadata {
    pub name: String,
    pub event_type: String,
    pub priority: u32,
    pub async_capable: bool,
}
```

## Error Handling

**Error Types**:

```rust
pub enum EventBusError {
    HandlerNotFound(String),
    PublishFailed(String),
    SubscriptionFailed(String),
    InvalidEventType(String),
    HandlerExecutionFailed { handler: String, reason: String },
}
```

**Error Handling Strategy**:

1. **Handler Errors**: Caught and logged; don't stop other handlers
2. **Publish Errors**: Returned to publisher for handling
3. **Subscription Errors**: Returned to subscriber for handling
4. **Validation Errors**: Caught at event creation time

**Logging**:

- All errors logged with context
- Handler execution failures logged with event details
- Event flow traced through correlation IDs

## Testing Strategy

### Unit Testing

**Event Bus Tests**:

- Publishing events to registered handlers
- Handler invocation in correct order
- Error handling without stopping other handlers
- Subscription and unsubscription

**Handler Tests**:

- Handler processes events correctly
- Handler errors are caught and logged
- Handler idempotency (safe to call multiple times)
- Handler state management

**Event Tests**:

- Event creation and validation
- Event serialization/deserialization
- Event metadata accuracy

### Integration Testing

**Pub/Sub Tests**:

- Multiple subscribers receive same event
- Event chains (handler publishes new event)
- Subscriber registration at runtime
- Dynamic handler addition/removal

**System Tests**:

- Event flow through multiple components
- Error propagation and recovery
- Event ordering and timing
- Performance under load

### Property-Based Testing

**Properties to Verify**:

- All published events reach registered subscribers
- Handler errors don't prevent other handlers from executing
- Event data integrity through publish/subscribe cycle
- Subscription/unsubscription consistency

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Event Delivery Guarantee

*For any* event published to the event bus and any handler subscribed to that event type, the handler SHALL be invoked with the published event.

**Validates: Requirements F12-2, F12-4**

**Rationale**: This property ensures that the pub/sub pattern works correctly—subscribers receive events they're interested in.

### Property 2: Handler Isolation

*For any* set of handlers subscribed to the same event type, if one handler throws an error, all other handlers SHALL still be invoked.

**Validates: Requirements F12-3**

**Rationale**: This property ensures that handler errors don't cascade and prevent other handlers from processing events.

### Property 3: Publisher Independence

*For any* publisher emitting an event, the publisher SHALL not require knowledge of or direct dependency on any subscriber.

**Validates: Requirements F12-4**

**Rationale**: This property ensures loose coupling—publishers and subscribers are independent.

### Property 4: Event Immutability

*For any* event published to the event bus, the event data SHALL not be modified during handler execution.

**Validates: Requirements F12-2**

**Rationale**: This property ensures event integrity and prevents handlers from affecting other handlers' view of the event.

### Property 5: Subscription Consistency

*For any* handler subscribed to an event type, all future events of that type (published after subscription) SHALL be delivered to that handler until unsubscribed.

**Validates: Requirements F12-4**

**Rationale**: This property ensures that subscriptions work reliably and consistently.

## Exit Criteria

- [ ] Event flows analyzed and documented (Requirement F12-1)
- [ ] Event bus implemented with publish/subscribe interface (Requirement F12-2)
- [ ] Event handlers created with error handling (Requirement F12-3)
- [ ] Pub/sub patterns applied and tested (Requirement F12-4)
- [ ] `cargo build` succeeds with no warnings (Requirement F12-2)
- [ ] `cargo test --all` passes with 80%+ coverage
- [ ] Event-driven documentation provided with examples
- [ ] All correctness properties verified through tests
