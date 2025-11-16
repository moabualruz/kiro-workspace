package {{package}}.domain.events.examples

import {{package}}.domain.events.BaseDomainEvent
import {{package}}.domain.events.IntegrationEvent
import java.time.Instant
import java.util.UUID

/**
 * Domain event representing the creation of a new user in the system.
 *
 * This event is published when:
 * - A new user successfully registers
 * - An admin creates a user account
 * - A user is imported from an external system
 *
 * Consumers of this event might:
 * - Send a welcome email
 * - Create a user profile in a separate service
 * - Update analytics/reporting databases
 * - Trigger onboarding workflows
 *
 * Event Naming: Past tense verb (Created, not Create)
 * Aggregate: User
 * Action: Created
 */
data class UserCreatedEvent(
    override val aggregateId: UUID, // userId
    override val tenantId: UUID,
    val email: String,
    val name: String,
    val role: String,
    val isEmailVerified: Boolean = false,
    override val eventId: UUID = UUID.randomUUID(),
    override val occurredAt: Instant = Instant.now()
) : BaseDomainEvent(), IntegrationEvent {
    override val aggregateType = "User"
    override val eventType = "UserCreated"
    override val version = 1

    init {
        require(email.isNotBlank()) { "Email must not be blank" }
        require(name.isNotBlank()) { "Name must not be blank" }
        require(role.isNotBlank()) { "Role must not be blank" }
    }
}

/**
 * Version 2 of UserCreatedEvent with additional fields.
 * Demonstrates schema evolution with backward compatibility.
 *
 * Changes from v1:
 * - Added phoneNumber (optional, nullable for backward compatibility)
 * - Added registrationSource (optional, nullable for backward compatibility)
 *
 * Migration strategy: Upcaster will convert v1 events to v2 by setting new fields to null.
 */
data class UserCreatedEventV2(
    override val aggregateId: UUID,
    override val tenantId: UUID,
    val email: String,
    val name: String,
    val role: String,
    val isEmailVerified: Boolean = false,
    val phoneNumber: String? = null, // New in v2
    val registrationSource: String? = null, // New in v2 (e.g., "web", "mobile", "admin")
    override val eventId: UUID = UUID.randomUUID(),
    override val occurredAt: Instant = Instant.now()
) : BaseDomainEvent(), IntegrationEvent {
    override val aggregateType = "User"
    override val eventType = "UserCreated"
    override val version = 2

    init {
        require(email.isNotBlank()) { "Email must not be blank" }
        require(name.isNotBlank()) { "Name must not be blank" }
        require(role.isNotBlank()) { "Role must not be blank" }
    }
}
