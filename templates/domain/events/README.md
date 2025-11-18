# Domain Event Templates

This directory contains templates and examples for implementing domain events in a Spring Boot + Kotlin application with support for both monolith and microservices modes.

## Overview

Domain events represent significant occurrences within a bounded context that domain experts care about. They are immutable facts about something that has already happened in the domain.

## Directory Structure

```
templates/domain/events/
├── DomainEvent.kt                    # Base interface and abstract class
├── EventSerializer.kt                # Serialization utilities (JSON, Avro, Protobuf)
├── examples/                         # Example domain events
│   ├── UserCreatedEvent.kt
│   ├── OrderPlacedEvent.kt
│   ├── PaymentProcessedEvent.kt
│   └── InventoryReservedEvent.kt
├── publishers/                       # Event publishing implementations
│   ├── EventPublisher.kt            # Publisher interface
│   ├── SpringEventPublisher.kt      # In-process publishing (monolith mode)
│   ├── KafkaEventPublisher.kt       # External publishing (microservices mode)
│   └── CompositeEventPublisher.kt   # Dual publishing (both modes)
├── handlers/                         # Event handler templates
│   └── EventHandler.kt              # Synchronous, async, and transactional handlers
├── versioning/                       # Event versioning and upcasting
│   ├── EventUpcaster.kt             # Upcaster interface and registry
│   └── UserCreatedEventUpcaster.kt  # Example upcaster
└── README.md                         # This file
```

## Event Naming Conventions

### Event Names

Events should be named in **past tense** to indicate that something has already happened:

✅ **Good Examples:**

- `UserCreated` (not `CreateUser` or `UserCreate`)
- `OrderPlaced` (not `PlaceOrder`)
- `PaymentProcessed` (not `ProcessPayment`)
- `InventoryReserved` (not `ReserveInventory`)
- `EmailSent` (not `SendEmail`)

❌ **Bad Examples:**

- `CreateUser` (imperative, sounds like a command)
- `UserCreate` (awkward grammar)
- `ProcessPayment` (imperative)

### Event Class Names

Two common patterns:

1. **With "Event" suffix** (more explicit):
   - `UserCreatedEvent`
   - `OrderPlacedEvent`
   - `PaymentProcessedEvent`

2. **Without "Event" suffix** (shorter, more common):
   - `UserCreated`
   - `OrderPlaced`
   - `PaymentProcessed`

**Recommendation:** Choose one pattern and use it consistently across your codebase. The examples in this template use the "Event" suffix for clarity.

### Event Type String

The `eventType` field should match the event name without the "Event" suffix:

```kotlin
data class UserCreatedEvent(...) : BaseDomainEvent() {
    override val eventType = "UserCreated" // Not "UserCreatedEvent"
}
```

### Package Structure

Organize events by aggregate or bounded context:

```
com.example.project.domain.events/
├── user/
│   ├── UserCreatedEvent.kt
│   ├── UserUpdatedEvent.kt
│   └── UserDeletedEvent.kt
├── order/
│   ├── OrderPlacedEvent.kt
│   ├── OrderCancelledEvent.kt
│   └── OrderShippedEvent.kt
└── payment/
    ├── PaymentProcessedEvent.kt
    └── PaymentFailedEvent.kt
```

## Event Design Best Practices

### 1. Events Are Immutable

All event properties should be `val` (not `var`):

```kotlin
data class UserCreatedEvent(
    val email: String,        // ✅ Immutable
    val name: String,         // ✅ Immutable
    var status: String        // ❌ Mutable - DON'T DO THIS
)
```

### 2. Events Contain All Necessary Data

Events should be self-contained with all information needed to understand what happened:

```kotlin
// ✅ Good: Contains all necessary data
data class OrderPlacedEvent(
    val orderId: UUID,
    val customerId: UUID,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal,
    val shippingAddress: Address
)

// ❌ Bad: Missing critical information
data class OrderPlacedEvent(
    val orderId: UUID
    // Missing customer, items, amount, etc.
)
```

### 3. Events Include Metadata

Always include standard metadata fields:

```kotlin
data class UserCreatedEvent(...) : BaseDomainEvent() {
    override val eventId: UUID = UUID.randomUUID()      // Unique event ID
    override val tenantId: UUID                         // Multi-tenancy
    override val occurredAt: Instant = Instant.now()    // Timestamp
    override val aggregateId: UUID                      // User ID
    override val aggregateType = "User"                 // Aggregate type
    override val eventType = "UserCreated"              // Event type
    override val version = 1                            // Schema version
}
```

### 4. Use Value Objects for Complex Data

Embed value objects instead of primitive types:

```kotlin
// ✅ Good: Using value objects
data class OrderPlacedEvent(
    val shippingAddress: Address,
    val billingAddress: Address,
    val items: List<OrderItem>
)

data class Address(
    val street: String,
    val city: String,
    val postalCode: String,
    val country: String
)

// ❌ Bad: Using primitives
data class OrderPlacedEvent(
    val shippingStreet: String,
    val shippingCity: String,
    val shippingPostalCode: String,
    // ... many more fields
)
```

### 5. Validate Event Data

Add validation in the `init` block:

```kotlin
data class UserCreatedEvent(
    val email: String,
    val name: String
) : BaseDomainEvent() {
    init {
        require(email.isNotBlank()) { "Email must not be blank" }
        require(name.isNotBlank()) { "Name must not be blank" }
    }
}
```

## Event Publishing Patterns

### Domain Events vs Integration Events

- **Domain Events**: Internal to the bounded context, published via Spring Events
- **Integration Events**: Cross bounded context boundaries, published via Kafka

Mark integration events with the `IntegrationEvent` interface:

```kotlin
// Internal event (Spring Events only)
data class UserPasswordChanged(...) : BaseDomainEvent()

// Integration event (Spring Events + Kafka)
data class UserCreatedEvent(...) : BaseDomainEvent(), IntegrationEvent
```

### Publishing Modes

#### Monolith Mode (Development, Testing)

```kotlin
// Only Spring Events (in-process)
@Component
class UserService(
    private val eventPublisher: SpringEventPublisher
) {
    fun createUser(email: String, name: String): User {
        val user = User(email, name)
        userRepository.save(user)
        
        val event = UserCreatedEvent(
            aggregateId = user.id,
            tenantId = user.tenantId,
            email = user.email,
            name = user.name
        )
        
        eventPublisher.publish(event)
        return user
    }
}
```

#### Microservices Mode (Production)

```kotlin
// Both Spring Events and Kafka
@Component
class UserService(
    private val eventPublisher: CompositeEventPublisher
) {
    fun createUser(email: String, name: String): User {
        val user = User(email, name)
        userRepository.save(user)
        
        val event = UserCreatedEvent(
            aggregateId = user.id,
            tenantId = user.tenantId,
            email = user.email,
            name = user.name
        )
        
        // Publishes to Spring Events (local) and Kafka (external)
        eventPublisher.publish(event)
        return user
    }
}
```

## Event Handling Patterns

### Synchronous Handler

Blocks event publisher until handler completes:

```kotlin
@Component
class UserCreatedHandler {
    
    @EventListener
    fun handleUserCreated(event: UserCreatedEvent) {
        // Handle event synchronously
        logger.info("User created: ${event.email}")
    }
}
```

### Asynchronous Handler

Returns immediately, handler runs in background:

```kotlin
@Component
class UserCreatedEmailHandler {
    
    @Async
    @EventListener
    fun handleUserCreated(event: UserCreatedEvent) {
        // Handle event asynchronously
        sendWelcomeEmail(event.email)
    }
}
```

### Transactional Handler

Runs only after transaction commits:

```kotlin
@Component
class UserCreatedNotificationHandler {
    
    @TransactionalEventListener(phase = TransactionPhase.AFTER_COMMIT)
    fun handleUserCreated(event: UserCreatedEvent) {
        // Handle event only after transaction commits
        sendNotification(event.email)
    }
}
```

## Event Serialization

### JSON (Default)

Human-readable, good for debugging:

```kotlin
val serializer = JsonEventSerializer()
val json = serializer.serializeToString(event)
// {"eventId":"...","tenantId":"...","email":"user@example.com",...}
```

### Avro (Recommended for Kafka)

Compact binary format with strong schema evolution:

```kotlin
// Requires Avro schema definition and code generation
// See Kafka knowledge base for Avro integration
```

### Protobuf (High Performance)

Compact binary format, fastest serialization:

```kotlin
// Requires Protobuf schema definition and code generation
// See gRPC knowledge base for Protobuf integration
```

## Event Versioning

### Version Number

Always include a version number in events:

```kotlin
data class UserCreatedEvent(...) : BaseDomainEvent() {
    override val version = 1 // Start at 1, increment for breaking changes
}
```

### Schema Evolution

#### Additive Changes (Backward Compatible)

Add new optional fields:

```kotlin
// v1
data class UserCreatedEvent(
    val email: String,
    val name: String
) : BaseDomainEvent() {
    override val version = 1
}

// v2: Added optional fields
data class UserCreatedEventV2(
    val email: String,
    val name: String,
    val phoneNumber: String? = null,      // New optional field
    val registrationSource: String? = null // New optional field
) : BaseDomainEvent() {
    override val version = 2
}
```

#### Breaking Changes (Requires Upcasting)

Change field types or remove fields:

```kotlin
// v1
data class UserCreatedEvent(
    val role: String // "USER", "ADMIN"
) : BaseDomainEvent() {
    override val version = 1
}

// v2: Changed role from String to enum
data class UserCreatedEventV2(
    val role: Role // enum: USER, ADMIN, MODERATOR
) : BaseDomainEvent() {
    override val version = 2
}

// Upcaster to migrate v1 → v2
@Component
class UserCreatedV1ToV2Upcaster : EventUpcaster<UserCreatedEvent, UserCreatedEventV2> {
    override fun upcast(event: UserCreatedEvent): UserCreatedEventV2 {
        val role = Role.valueOf(event.role.uppercase())
        return UserCreatedEventV2(
            role = role,
            // ... other fields
        )
    }
}
```

## Kafka Topic Naming

### Pattern

```
{prefix}.{aggregateType}.{eventType}
```

### Examples

- `events.user.usercreated`
- `events.order.orderplaced`
- `events.payment.paymentprocessed`

### Multi-Tenant Topics

Option 1: Single topic per event type (recommended):

```
events.user.usercreated
```

- Partition by tenantId for isolation
- Simpler topic management

Option 2: Topic per tenant:

```
events.tenant-123.user.usercreated
```

- Stronger isolation
- More topics to manage

## Testing Events

### Unit Tests

Test event creation and validation:

```kotlin
@Test
fun `should create UserCreatedEvent with valid data`() {
    val event = UserCreatedEvent(
        aggregateId = UUID.randomUUID(),
        tenantId = UUID.randomUUID(),
        email = "user@example.com",
        name = "John Doe",
        role = "USER"
    )
    
    assertThat(event.eventType).isEqualTo("UserCreated")
    assertThat(event.version).isEqualTo(1)
    assertThat(event.email).isEqualTo("user@example.com")
}

@Test
fun `should fail when email is blank`() {
    assertThrows<IllegalArgumentException> {
        UserCreatedEvent(
            aggregateId = UUID.randomUUID(),
            tenantId = UUID.randomUUID(),
            email = "", // Invalid
            name = "John Doe",
            role = "USER"
        )
    }
}
```

### Integration Tests

Test event publishing and handling:

```kotlin
@SpringBootTest
@Testcontainers
class UserEventIntegrationTest {
    
    @Autowired
    lateinit var eventPublisher: EventPublisher
    
    @Autowired
    lateinit var eventCaptor: EventCaptor
    
    @Test
    fun `should publish and handle UserCreatedEvent`() {
        val event = UserCreatedEvent(
            aggregateId = UUID.randomUUID(),
            tenantId = UUID.randomUUID(),
            email = "user@example.com",
            name = "John Doe",
            role = "USER"
        )
        
        eventPublisher.publish(event)
        
        // Verify event was handled
        await().atMost(5, TimeUnit.SECONDS).until {
            eventCaptor.hasEvent(UserCreatedEvent::class.java)
        }
    }
}
```

## References

- [Domain Events Design - Microsoft](https://learn.microsoft.com/en-us/dotnet/architecture/microservices/microservice-ddd-cqrs-patterns/domain-events-design-implementation)
- [Spring Modulith Events](https://docs.spring.io/spring-modulith/reference/events.html)
- [Event Versioning Strategies](https://theburningmonk.com/2025/04/event-versioning-strategies-for-event-driven-architectures/)
- [Schema Evolution Comparison](https://www.javacodegeeks.com/2025/06/schema-evolution-in-apache-avro-protobuf-and-json-schema.html)
- [Event-Driven Architecture Patterns](https://utkuapaydin.medium.com/event-driven-architecture-design-patterns-and-anti-patterns-from-the-trenches-92c411ede5a8)

## Related Knowledge Base Articles

- `/knowledge-base/messaging/kafka/` - Kafka event-driven architecture
- `/knowledge-base/architecture/event-sourcing/` - Event sourcing patterns
- `/knowledge-base/architecture/microservices/` - Microservices communication
- `/boilerplates/kotlin-spring-boot-enterprise/` - Spring Boot boilerplate with events

## License

These templates are part of the Enterprise Workspace Enhancement project and are provided as-is for use in your projects.
