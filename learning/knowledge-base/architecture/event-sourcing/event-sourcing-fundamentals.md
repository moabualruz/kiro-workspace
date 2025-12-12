# Event Sourcing Fundamentals

## Overview

Event sourcing is an architectural pattern where all changes to application state are captured as a sequence of immutable events. Instead of storing the current state of an entity, you store the complete history of state-changing events.

## Core Concepts

### Events

An event represents something that happened in the domain. Events are:

- **Immutable**: Once created, events cannot be changed
- **Timestamped**: Include when the event occurred
- **Domain-focused**: Named using ubiquitous language (e.g., `OrderPlaced`, `PaymentProcessed`)
- **Complete**: Contain all data needed to understand what happened
- **Versioned**: Include version information for schema evolution

### Event Stream

An event stream is a sequence of events for a specific aggregate or entity. Events in a stream are ordered chronologically and represent the complete history of changes.

### Aggregate

An aggregate is a cluster of domain objects treated as a single unit. In event sourcing:

- Aggregates are identified by a unique ID
- State is reconstructed by replaying events
- Commands are applied to aggregates, producing events
- Aggregates enforce business rules and invariants

### Event Store

The event store is the persistent storage for all events. It provides:

- Append-only storage (events are never modified)
- Efficient retrieval of events by aggregate ID
- Ordering guarantees
- Snapshot support for performance

## Event Sourcing Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    Application Layer                         │
├─────────────────────────────────────────────────────────────┤
│                                                               │
│  Command Handler  →  Aggregate  →  Events  →  Event Store   │
│                                                               │
│  Query Handler    ←  Read Model  ←  Projections             │
│                                                               │
└─────────────────────────────────────────────────────────────┘
```

## Event Sourcing Workflow

### 1. Command Execution

```
User Action → Command → Command Handler → Aggregate
```

A user action triggers a command. The command handler loads the aggregate and applies the command.

### 2. Event Generation

```
Aggregate → Validate Business Rules → Generate Events
```

The aggregate validates the command against business rules and generates events representing the state changes.

### 3. Event Persistence

```
Events → Event Store → Append to Event Stream
```

Events are persisted to the event store in order.

### 4. State Reconstruction

```
Event Stream → Replay Events → Current State
```

The current state is reconstructed by replaying all events from the beginning.

### 5. Read Model Update

```
Events → Projections → Read Models
```

Events are projected into read models optimized for queries.

## Key Principles

### 1. Immutability

Events are immutable. Once created, they cannot be changed. This ensures:

- Complete audit trail
- Ability to replay history
- Temporal queries

### 2. Append-Only

The event store is append-only. New events are added, but existing events are never modified or deleted.

### 3. Event Ordering

Events are ordered chronologically within an aggregate stream. This ordering is critical for correct state reconstruction.

### 4. Complete History

All state changes are captured as events. The complete history is available for analysis and debugging.

### 5. Temporal Queries

You can query the state of an aggregate at any point in time by replaying events up to that point.

## Event Design

### Event Naming

Use past tense, domain-focused names:

```kotlin
// Good
data class OrderPlaced(val orderId: String, val customerId: String, val items: List<OrderItem>)
data class PaymentProcessed(val orderId: String, val amount: BigDecimal)
data class OrderShipped(val orderId: String, val trackingNumber: String)

// Avoid
data class OrderEvent(val type: String, val data: Map<String, Any>)
data class Update(val id: String, val changes: Map<String, Any>)
```

### Event Content

Events should contain:

- **Aggregate ID**: Identifies which aggregate the event belongs to
- **Event ID**: Unique identifier for the event
- **Timestamp**: When the event occurred
- **Version**: Event version for schema evolution
- **Data**: All relevant information about what happened

```kotlin
abstract class DomainEvent {
    abstract val aggregateId: String
    abstract val eventId: String
    abstract val timestamp: Instant
    abstract val version: Int
}

data class OrderPlaced(
    override val aggregateId: String,
    override val eventId: String,
    override val timestamp: Instant,
    override val version: Int = 1,
    val customerId: String,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal
) : DomainEvent()
```

### Event Granularity

Events should represent meaningful domain concepts:

```kotlin
// Good - Specific events
data class OrderPlaced(...)
data class OrderItemAdded(...)
data class OrderItemRemoved(...)
data class OrderConfirmed(...)

// Avoid - Generic events
data class OrderUpdated(val changes: Map<String, Any>)
```

## State Reconstruction

### Basic Replay

```kotlin
class Order {
    var id: String = ""
    var customerId: String = ""
    var items: MutableList<OrderItem> = mutableListOf()
    var status: OrderStatus = OrderStatus.PENDING
    var totalAmount: BigDecimal = BigDecimal.ZERO

    fun applyEvent(event: DomainEvent) {
        when (event) {
            is OrderPlaced -> {
                this.id = event.aggregateId
                this.customerId = event.customerId
                this.items = event.items.toMutableList()
                this.totalAmount = event.totalAmount
                this.status = OrderStatus.PLACED
            }
            is OrderItemAdded -> {
                this.items.add(event.item)
                this.totalAmount += event.item.price
            }
            is OrderConfirmed -> {
                this.status = OrderStatus.CONFIRMED
            }
            is OrderShipped -> {
                this.status = OrderStatus.SHIPPED
            }
        }
    }

    companion object {
        fun fromEvents(events: List<DomainEvent>): Order {
            val order = Order()
            events.forEach { order.applyEvent(it) }
            return order
        }
    }
}
```

### Efficient Replay with Snapshots

For aggregates with long event histories, snapshots reduce replay time:

```kotlin
data class OrderSnapshot(
    val aggregateId: String,
    val version: Int,
    val state: Order
)

class OrderRepository(private val eventStore: EventStore) {
    fun getOrder(orderId: String): Order {
        // Load latest snapshot
        val snapshot = eventStore.getLatestSnapshot(orderId)
        
        // Replay events after snapshot
        val events = if (snapshot != null) {
            eventStore.getEventsSince(orderId, snapshot.version)
        } else {
            eventStore.getAllEvents(orderId)
        }
        
        // Reconstruct state
        val order = snapshot?.state?.copy() ?: Order()
        events.forEach { order.applyEvent(it) }
        
        return order
    }
}
```

## Benefits of Event Sourcing

### 1. Complete Audit Trail

Every change is recorded as an event. You have a complete history of what happened and when.

### 2. Temporal Queries

Query the state of an aggregate at any point in time:

```kotlin
fun getOrderStateAt(orderId: String, timestamp: Instant): Order {
    val events = eventStore.getEventsUntil(orderId, timestamp)
    return Order.fromEvents(events)
}
```

### 3. Debugging and Troubleshooting

Replay events to understand exactly what happened:

```kotlin
fun debugOrder(orderId: String) {
    val events = eventStore.getAllEvents(orderId)
    events.forEach { event ->
        println("${event.timestamp}: ${event::class.simpleName} - $event")
    }
}
```

### 4. Event-Driven Architecture

Events naturally fit into event-driven systems:

```kotlin
class OrderEventHandler {
    fun handle(event: OrderPlaced) {
        // Send confirmation email
        emailService.sendOrderConfirmation(event.customerId, event.aggregateId)
        
        // Update inventory
        inventoryService.reserveItems(event.items)
    }
}
```

### 5. Scalability

Read and write models can be scaled independently:

```
Write Model (Event Store)  ←  Commands
                           ↓
                        Events
                           ↓
Read Models (Projections)  →  Queries
```

## Challenges of Event Sourcing

### 1. Eventual Consistency

Read models are eventually consistent with the write model. There's a delay between when an event is stored and when projections are updated.

### 2. Event Versioning

As your domain evolves, event schemas change. You need strategies for handling old events.

### 3. Storage Growth

Event stores grow continuously. You need strategies for archival and cleanup.

### 4. Complexity

Event sourcing adds complexity. It's not suitable for simple CRUD applications.

### 5. Testing

Testing event-sourced systems requires understanding event replay and eventual consistency.

## When to Use Event Sourcing

Event sourcing is valuable for:

- **Audit-critical systems**: Healthcare, finance, compliance
- **Complex domain logic**: Systems with intricate business rules
- **Temporal queries**: Need to know historical state
- **Event-driven architectures**: Natural fit with event streams
- **Debugging**: Complete history for investigation
- **Regulatory compliance**: Immutable audit trails

## When NOT to Use Event Sourcing

Consider alternatives for:

- **Simple CRUD applications**: Overhead not justified
- **Real-time consistency**: Eventual consistency may not fit
- **High-frequency updates**: Performance overhead
- **Simple read patterns**: Standard databases more efficient

## Kotlin Example: Order Aggregate

```kotlin
sealed class OrderEvent : DomainEvent()

data class OrderPlaced(
    override val aggregateId: String,
    override val eventId: String,
    override val timestamp: Instant,
    override val version: Int = 1,
    val customerId: String,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal
) : OrderEvent()

data class OrderItemAdded(
    override val aggregateId: String,
    override val eventId: String,
    override val timestamp: Instant,
    override val version: Int = 1,
    val item: OrderItem
) : OrderEvent()

data class OrderConfirmed(
    override val aggregateId: String,
    override val eventId: String,
    override val timestamp: Instant,
    override val version: Int = 1
) : OrderEvent()

class Order {
    var id: String = ""
    var customerId: String = ""
    var items: MutableList<OrderItem> = mutableListOf()
    var status: OrderStatus = OrderStatus.PENDING
    var totalAmount: BigDecimal = BigDecimal.ZERO
    var version: Int = 0

    fun placeOrder(customerId: String, items: List<OrderItem>): OrderPlaced {
        val totalAmount = items.sumOf { it.price }
        return OrderPlaced(
            aggregateId = UUID.randomUUID().toString(),
            eventId = UUID.randomUUID().toString(),
            timestamp = Instant.now(),
            customerId = customerId,
            items = items,
            totalAmount = totalAmount
        ).also { applyEvent(it) }
    }

    fun addItem(item: OrderItem): OrderItemAdded {
        return OrderItemAdded(
            aggregateId = id,
            eventId = UUID.randomUUID().toString(),
            timestamp = Instant.now(),
            item = item
        ).also { applyEvent(it) }
    }

    fun confirm(): OrderConfirmed {
        return OrderConfirmed(
            aggregateId = id,
            eventId = UUID.randomUUID().toString(),
            timestamp = Instant.now()
        ).also { applyEvent(it) }
    }

    fun applyEvent(event: OrderEvent) {
        when (event) {
            is OrderPlaced -> {
                this.id = event.aggregateId
                this.customerId = event.customerId
                this.items = event.items.toMutableList()
                this.totalAmount = event.totalAmount
                this.status = OrderStatus.PLACED
            }
            is OrderItemAdded -> {
                this.items.add(event.item)
                this.totalAmount += event.item.price
            }
            is OrderConfirmed -> {
                this.status = OrderStatus.CONFIRMED
            }
        }
        this.version++
    }

    companion object {
        fun fromEvents(events: List<OrderEvent>): Order {
            val order = Order()
            events.forEach { order.applyEvent(it) }
            return order
        }
    }
}

enum class OrderStatus {
    PENDING, PLACED, CONFIRMED, SHIPPED, DELIVERED, CANCELLED
}

data class OrderItem(val productId: String, val quantity: Int, val price: BigDecimal)
```

## Next Steps

- Explore [Event Store Design](event-store-design.md) for implementation details
- Learn about [Event Replay and Projections](event-replay-projections.md) for building read models
- Understand [CQRS](cqrs-command-query.md) for separating read and write concerns
- Study [Event Versioning](event-versioning-upcasting.md) for schema evolution
