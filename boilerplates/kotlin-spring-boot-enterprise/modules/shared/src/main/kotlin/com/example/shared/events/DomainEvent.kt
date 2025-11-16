package com.example.shared.events

import java.time.Instant
import java.util.UUID

/**
 * Base interface for all domain events in the system.
 * Events can be published via Spring Events (monolith) or Kafka (microservices).
 */
interface DomainEvent {
    val eventId: String
    val eventType: String
    val occurredAt: Instant
    val tenantId: String?
    val aggregateId: String
    val aggregateType: String
}

/**
 * Abstract base class for domain events with common properties.
 */
abstract class BaseDomainEvent(
    override val eventId: String = UUID.randomUUID().toString(),
    override val occurredAt: Instant = Instant.now(),
    override val tenantId: String? = null
) : DomainEvent {
    abstract override val eventType: String
    abstract override val aggregateId: String
    abstract override val aggregateType: String
}
