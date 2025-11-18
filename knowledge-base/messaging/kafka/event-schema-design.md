# Event Schema Design

## Overview

Event schema design is critical for building maintainable, evolvable event-driven systems. Well-designed schemas enable backward and forward compatibility, clear contracts between services, and long-term system evolution.

## Schema Design Principles

### 1. Self-Describing Events

Events should be self-contained and understandable without external context.

```kotlin
// ❌ Bad: Requires external context
data class OrderEvent(
    val id: String,
    val status: String
)

// ✅ Good: Self-describing
data class OrderCreatedEvent(
    val eventId: UUID,
    val eventType: String = "OrderCreated",
    val eventVersion: Int = 1,
    val occurredAt: Instant,
    val tenantId: UUID,
    val aggregateId: UUID,
    val aggregateType: String = "Order",
    val order: OrderData
)

data class OrderData(
    val orderId: UUID,
    val customerId: UUID,
    val items: List<OrderItem>,
    val totalAmount: Money,
    val currency: String,
    val status: OrderStatus
)
```

### 2. Include Metadata

Every event should include standard metadata fields.

**Required Metadata**:

- `eventId`: Unique identifier for the event (UUID)
- `eventType`: Type of event (e.g., "OrderCreated")
- `eventVersion`: Schema version number
- `occurredAt`: Timestamp when event occurred (ISO 8601)
- `aggregateId`: ID of the entity that generated the event
- `aggregateType`: Type of aggregate (e.g., "Order")

**Multi-Tenant Metadata**:

- `tenantId`: Tenant identifier for isolation
- `tenantSchema`: Database schema name (if schema-per-tenant)

**Tracing Metadata**:

- `correlationId`: ID to trace related events
- `causationId`: ID of the event that caused this event
- `userId`: User who triggered the event (if applicable)

```kotlin
interface DomainEvent {
    val eventId: UUID
    val eventType: String
    val eventVersion: Int
    val occurredAt: Instant
    val tenantId: UUID
    val aggregateId: UUID
    val aggregateType: String
    val correlationId: UUID?
    val causationId: UUID?
    val userId: UUID?
}
```

### 3. Use Explicit Types

Avoid primitive obsession; use value objects and enums.

```kotlin
// ❌ Bad: Primitive types
data class PaymentProcessedEvent(
    val amount: Double, // What currency?
    val status: String, // What are valid values?
    val timestamp: Long // What timezone?
)

// ✅ Good: Explicit types
data class PaymentProcessedEvent(
    override val eventId: UUID = UUID.randomUUID(),
    override val eventType: String = "PaymentProcessed",
    override val eventVersion: Int = 1,
    override val occurredAt: Instant = Instant.now(),
    override val tenantId: UUID,
    override val aggregateId: UUID,
    override val aggregateType: String = "Payment",
    val payment: PaymentData
) : DomainEvent

data class PaymentData(
    val paymentId: UUID,
    val amount: Money,
    val status: PaymentStatus,
    val method: PaymentMethod,
    val processedAt: Instant
)

data class Money(
    val amount: BigDecimal,
    val currency: Currency
)

enum class PaymentStatus {
    PENDING, PROCESSING, COMPLETED, FAILED, REFUNDED
}

enum class PaymentMethod {
    CREDIT_CARD, DEBIT_CARD, BANK_TRANSFER, WALLET
}
```

### 4. Avoid Nulls When Possible

Use optional fields sparingly; prefer explicit states.

```kotlin
// ❌ Bad: Nullable fields create ambiguity
data class OrderShippedEvent(
    val trackingNumber: String?, // null = not shipped yet? or no tracking?
    val carrier: String?
)

// ✅ Good: Explicit states
sealed class OrderEvent

data class OrderShippedEvent(
    val trackingNumber: String,
    val carrier: Carrier,
    val estimatedDelivery: LocalDate
) : OrderEvent

data class OrderShippedWithoutTrackingEvent(
    val carrier: Carrier,
    val reason: String
) : OrderEvent
```

## Schema Evolution Strategies

### Strategy 1: Additive Changes Only (Recommended)

**Rule**: Only add new optional fields; never remove or rename fields.

```kotlin
// Version 1
data class UserCreatedEventV1(
    val eventId: UUID,
    val eventVersion: Int = 1,
    val userId: UUID,
    val email: String,
    val name: String
)

// Version 2: Added optional fields
data class UserCreatedEventV2(
    val eventId: UUID,
    val eventVersion: Int = 2,
    val userId: UUID,
    val email: String,
    val name: String,
    val phoneNumber: String? = null, // New optional field
    val preferences: UserPreferences? = null // New optional field
)
```

**Benefits**:

- Backward compatible (old consumers can read new events)
- Forward compatible (new consumers can read old events)
- No migration required

**Limitations**:

- Schema grows over time
- Cannot remove obsolete fields

### Strategy 2: Version Field Inside Event

**Rule**: Include version number in event payload; consumers handle multiple versions.

```kotlin
sealed interface UserCreatedEvent {
    val eventVersion: Int
}

data class UserCreatedEventV1(
    override val eventVersion: Int = 1,
    val userId: UUID,
    val email: String,
    val name: String
) : UserCreatedEvent

data class UserCreatedEventV2(
    override val eventVersion: Int = 2,
    val userId: UUID,
    val email: String,
    val firstName: String, // Renamed from 'name'
    val lastName: String,
    val phoneNumber: String?
) : UserCreatedEvent

// Consumer handles both versions
fun handleUserCreated(event: UserCreatedEvent) {
    when (event) {
        is UserCreatedEventV1 -> {
            // Handle V1
            val fullName = event.name
        }
        is UserCreatedEventV2 -> {
            // Handle V2
            val fullName = "${event.firstName} ${event.lastName}"
        }
    }
}
```

### Strategy 3: Separate Topics Per Version

**Rule**: Create new topic for each major version.

```
users.user.created.v1
users.user.created.v2
users.user.created.v3
```

**Benefits**:

- Clean separation between versions
- Easy to deprecate old versions
- No version handling in consumer code

**Limitations**:

- Topic proliferation
- Consumers must subscribe to multiple topics
- Harder to maintain

### Strategy 4: Schema Registry with Compatibility Rules

**Rule**: Use Confluent Schema Registry or similar to enforce compatibility.

```kotlin
// Avro schema with backward compatibility
{
  "type": "record",
  "name": "UserCreated",
  "namespace": "com.example.events",
  "fields": [
    {"name": "eventId", "type": "string"},
    {"name": "eventVersion", "type": "int", "default": 1},
    {"name": "userId", "type": "string"},
    {"name": "email", "type": "string"},
    {"name": "name", "type": "string"},
    {"name": "phoneNumber", "type": ["null", "string"], "default": null}
  ]
}
```

**Compatibility Modes**:

- **BACKWARD**: New schema can read old data
- **FORWARD**: Old schema can read new data
- **FULL**: Both backward and forward compatible
- **NONE**: No compatibility checks

## Schema Formats

### JSON Schema

**Pros**:

- Human-readable
- Easy to debug
- Wide language support
- Flexible

**Cons**:

- Larger payload size
- No built-in schema evolution
- Slower serialization

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "type": "object",
  "required": ["eventId", "eventType", "eventVersion", "occurredAt", "userId", "email"],
  "properties": {
    "eventId": {"type": "string", "format": "uuid"},
    "eventType": {"type": "string", "const": "UserCreated"},
    "eventVersion": {"type": "integer", "minimum": 1},
    "occurredAt": {"type": "string", "format": "date-time"},
    "userId": {"type": "string", "format": "uuid"},
    "email": {"type": "string", "format": "email"},
    "name": {"type": "string"},
    "phoneNumber": {"type": "string"}
  }
}
```

### Avro

**Pros**:

- Compact binary format
- Built-in schema evolution
- Schema registry integration
- Fast serialization

**Cons**:

- Not human-readable
- Requires schema registry
- More complex setup

```json
{
  "type": "record",
  "name": "UserCreatedEvent",
  "namespace": "com.example.events",
  "fields": [
    {"name": "eventId", "type": "string"},
    {"name": "eventType", "type": "string"},
    {"name": "eventVersion", "type": "int"},
    {"name": "occurredAt", "type": "long", "logicalType": "timestamp-millis"},
    {"name": "userId", "type": "string"},
    {"name": "email", "type": "string"},
    {"name": "name", "type": "string"},
    {"name": "phoneNumber", "type": ["null", "string"], "default": null}
  ]
}
```

### Protocol Buffers (Protobuf)

**Pros**:

- Very compact
- Fast serialization
- Strong typing
- Good for gRPC integration

**Cons**:

- Not human-readable
- Requires code generation
- Less flexible than JSON

```protobuf
syntax = "proto3";

package com.example.events;

message UserCreatedEvent {
  string event_id = 1;
  string event_type = 2;
  int32 event_version = 3;
  int64 occurred_at = 4;
  string user_id = 5;
  string email = 6;
  string name = 7;
  string phone_number = 8;
}
```

## Event Naming Conventions

### Event Type Names

Use past tense to indicate something has happened.

```
✅ Good:
- OrderCreated
- PaymentProcessed
- UserRegistered
- InventoryUpdated

❌ Bad:
- CreateOrder (command, not event)
- ProcessPayment (command)
- RegisterUser (command)
```

### Topic Names

Follow a consistent pattern: `<domain>.<entity>.<event-type>`

```
✅ Good:
- orders.order.created
- payments.payment.processed
- users.user.registered
- inventory.product.updated

❌ Bad:
- order-created (inconsistent separator)
- OrderCreated (not lowercase)
- created (missing context)
```

## Event Granularity

### Fine-Grained Events (Recommended)

Publish separate events for each business action.

```kotlin
// ✅ Good: Separate events
data class OrderCreatedEvent(...)
data class OrderPaidEvent(...)
data class OrderShippedEvent(...)
data class OrderDeliveredEvent(...)
```

**Benefits**:

- Clear intent
- Easy to subscribe to specific events
- Better for event sourcing
- Easier to version

### Coarse-Grained Events

Publish a single event with multiple changes.

```kotlin
// ❌ Less ideal: Single event with all changes
data class OrderUpdatedEvent(
    val orderId: UUID,
    val changes: List<OrderChange>
)

data class OrderChange(
    val field: String,
    val oldValue: Any?,
    val newValue: Any?
)
```

**Drawbacks**:

- Unclear intent
- Consumers must filter changes
- Harder to version
- Not suitable for event sourcing

## Event Payload Size

### Keep Events Small

**Guidelines**:

- Aim for < 1MB per event
- Include only essential data
- Use references for large objects
- Consider event enrichment patterns

```kotlin
// ❌ Bad: Large embedded data
data class OrderCreatedEvent(
    val orderId: UUID,
    val customer: Customer, // Full customer object (100+ fields)
    val items: List<OrderItem>, // Could be 1000s of items
    val invoicePdf: ByteArray // Large binary data
)

// ✅ Good: References and essential data
data class OrderCreatedEvent(
    val orderId: UUID,
    val customerId: UUID, // Reference
    val itemCount: Int,
    val totalAmount: Money,
    val invoiceUrl: String // URL to download PDF
)
```

## Event Enrichment Patterns

### Pattern 1: Minimal Event + Lookup

Publish minimal event; consumers fetch additional data.

```kotlin
// Event
data class OrderCreatedEvent(
    val orderId: UUID,
    val customerId: UUID
)

// Consumer fetches customer data
fun handleOrderCreated(event: OrderCreatedEvent) {
    val customer = customerService.getCustomer(event.customerId)
    // Process with customer data
}
```

### Pattern 2: Event Carry State Transfer

Include all necessary data in the event.

```kotlin
// Event includes customer snapshot
data class OrderCreatedEvent(
    val orderId: UUID,
    val customer: CustomerSnapshot
)

data class CustomerSnapshot(
    val customerId: UUID,
    val name: String,
    val email: String,
    val shippingAddress: Address
)
```

### Pattern 3: Event Enrichment Service

Separate service enriches events before publishing.

```kotlin
// Original event
val orderCreated = OrderCreatedEvent(orderId, customerId)

// Enrichment service adds customer data
val enrichedEvent = enrichmentService.enrich(orderCreated)

// Publish enriched event
producer.send(enrichedEvent)
```

## Kotlin Code Examples

### Base Event Interface

```kotlin
interface DomainEvent {
    val eventId: UUID
    val eventType: String
    val eventVersion: Int
    val occurredAt: Instant
    val tenantId: UUID
    val aggregateId: UUID
    val aggregateType: String
    val correlationId: UUID?
    val causationId: UUID?
    val userId: UUID?
}

abstract class BaseDomainEvent(
    override val eventId: UUID = UUID.randomUUID(),
    override val occurredAt: Instant = Instant.now(),
    override val correlationId: UUID? = null,
    override val causationId: UUID? = null,
    override val userId: UUID? = null
) : DomainEvent
```

### Concrete Event Example

```kotlin
data class OrderCreatedEvent(
    override val eventType: String = "OrderCreated",
    override val eventVersion: Int = 1,
    override val tenantId: UUID,
    override val aggregateId: UUID,
    override val aggregateType: String = "Order",
    val order: OrderData,
    override val eventId: UUID = UUID.randomUUID(),
    override val occurredAt: Instant = Instant.now(),
    override val correlationId: UUID? = null,
    override val causationId: UUID? = null,
    override val userId: UUID? = null
) : BaseDomainEvent(eventId, occurredAt, correlationId, causationId, userId)

data class OrderData(
    val orderId: UUID,
    val customerId: UUID,
    val items: List<OrderItem>,
    val totalAmount: Money,
    val status: OrderStatus,
    val createdAt: Instant
)

data class OrderItem(
    val productId: UUID,
    val quantity: Int,
    val unitPrice: Money,
    val totalPrice: Money
)

data class Money(
    val amount: BigDecimal,
    val currency: Currency
)

enum class OrderStatus {
    PENDING, CONFIRMED, PAID, SHIPPED, DELIVERED, CANCELLED
}
```

### Event Serialization

```kotlin
import com.fasterxml.jackson.databind.ObjectMapper
import com.fasterxml.jackson.module.kotlin.jacksonObjectMapper
import com.fasterxml.jackson.datatype.jsr310.JavaTimeModule

object EventSerializer {
    private val objectMapper: ObjectMapper = jacksonObjectMapper().apply {
        registerModule(JavaTimeModule())
    }
    
    fun <T : DomainEvent> serialize(event: T): String {
        return objectMapper.writeValueAsString(event)
    }
    
    inline fun <reified T : DomainEvent> deserialize(json: String): T {
        return objectMapper.readValue(json, T::class.java)
    }
}
```

## Best Practices

1. **Use semantic versioning**: Major.Minor.Patch for event versions
2. **Document breaking changes**: Maintain a changelog for each event type
3. **Test schema evolution**: Write tests for backward/forward compatibility
4. **Use schema registry**: Enforce compatibility rules automatically
5. **Keep events immutable**: Never modify published events
6. **Include all context**: Events should be self-contained
7. **Use strong types**: Avoid primitive obsession
8. **Version from day one**: Include version field in all events
9. **Plan for deprecation**: Have a strategy to retire old versions
10. **Monitor schema usage**: Track which versions are in use

## Anti-Patterns to Avoid

1. **Generic events**: `EntityUpdated` with field-level changes
2. **Missing metadata**: No event ID, timestamp, or version
3. **Mutable events**: Changing event structure after publishing
4. **Breaking changes**: Removing or renaming fields without versioning
5. **Large payloads**: Embedding entire aggregates or binary data
6. **Unclear naming**: Using present tense or vague names
7. **No versioning**: Assuming schema will never change
8. **Tight coupling**: Including implementation details in events

## Related Topics

- [Kafka Fundamentals](./kafka-fundamentals.md)
- [Tenant-Aware Topics](./tenant-aware-topics.md)
- [Event Sourcing](./event-sourcing.md)
- [CQRS with Kafka](./cqrs-kafka.md)
