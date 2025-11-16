package {{package}}.domain.events

import java.time.Instant
import java.util.UUID

/**
 * Base interface for all domain events in the system.
 *
 * Domain events represent significant occurrences within a bounded context that domain experts care about.
 * They are immutable facts about something that has already happened in the domain.
 *
 * Design Principles:
 * - Events are immutable (all properties are val, not var)
 * - Events are named in past tense (UserCreated, OrderPlaced, PaymentProcessed)
 * - Events contain all necessary data to understand what happened
 * - Events include metadata for tracing, auditing, and multi-tenancy
 *
 * Naming Convention: <Aggregate><Action>Event (e.g., UserCreatedEvent, OrderPlacedEvent)
 * Alternative: <Aggregate><Action> (e.g., UserCreated, OrderPlaced) - shorter, more common
 *
 * @see <a href="https://learn.microsoft.com/en-us/dotnet/architecture/microservices/microservice-ddd-cqrs-patterns/domain-events-design-implementation">Domain Events Design</a>
 */
interface DomainEvent {
    /**
     * Unique identifier for this event instance.
     * Used for idempotency checks and event deduplication.
     */
    val eventId: UUID

    /**
     * Tenant identifier for multi-tenant systems.
     * Used for tenant isolation and routing.
     */
    val tenantId: UUID

    /**
     * Timestamp when the event occurred in the domain.
     * Should be set when the domain action happens, not when the event is published.
     */
    val occurredAt: Instant

    /**
     * Identifier of the aggregate root that this event relates to.
     * Example: userId for UserCreated, orderId for OrderPlaced
     */
    val aggregateId: UUID

    /**
     * Type of the aggregate (e.g., "User", "Order", "Payment").
     * Used for event routing and filtering.
     */
    val aggregateType: String

    /**
     * Type of the event (e.g., "UserCreated", "OrderPlaced").
     * Used for event routing, filtering, and deserialization.
     */
    val eventType: String

    /**
     * Schema version of this event.
     * Used for event versioning and upcasting during schema evolution.
     * Start at 1 and increment for breaking changes.
     */
    val version: Int
}

/**
 * Abstract base class for domain events with common metadata.
 * Provides default implementations and validation.
 *
 * Usage:
 * ```kotlin
 * data class UserCreatedEvent(
 *     override val aggregateId: UUID,
 *     val email: String,
 *     val name: String,
 *     override val tenantId: UUID,
 *     override val eventId: UUID = UUID.randomUUID(),
 *     override val occurredAt: Instant = Instant.now()
 * ) : BaseDomainEvent() {
 *     override val aggregateType = "User"
 *     override val eventType = "UserCreated"
 *     override val version = 1
 * }
 * ```
 */
abstract class BaseDomainEvent : DomainEvent {
    override val eventId: UUID = UUID.randomUUID()
    override val occurredAt: Instant = Instant.now()
    override val version: Int = 1

    init {
        require(aggregateType.isNotBlank()) { "Aggregate type must not be blank" }
        require(eventType.isNotBlank()) { "Event type must not be blank" }
        require(version > 0) { "Version must be positive" }
    }

    override fun toString(): String {
        return "${this::class.simpleName}(eventId=$eventId, tenantId=$tenantId, aggregateId=$aggregateId, occurredAt=$occurredAt)"
    }

    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        if (other !is DomainEvent) return false
        return eventId == other.eventId
    }

    override fun hashCode(): Int {
        return eventId.hashCode()
    }
}

/**
 * Marker interface for events that should be published to external systems (Kafka, message bus).
 * Domain events without this marker are only published internally via Spring Events.
 *
 * Use this for events that:
 * - Need to be consumed by other bounded contexts/microservices
 * - Require guaranteed delivery and persistence
 * - Are part of the public API contract
 *
 * Example:
 * ```kotlin
 * data class UserCreatedEvent(...) : BaseDomainEvent(), IntegrationEvent
 * ```
 */
interface IntegrationEvent

/**
 * Metadata for event enrichment (optional).
 * Can be used to add correlation IDs, causation IDs, and other tracing information.
 */
data class EventMetadata(
    val correlationId: UUID? = null,
    val causationId: UUID? = null,
    val userId: UUID? = null,
    val source: String? = null,
    val additionalData: Map<String, Any> = emptyMap()
)
