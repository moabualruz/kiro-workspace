package com.example.identity.domain

import com.example.shared.events.BaseDomainEvent
import java.time.Instant

/**
 * Domain event published when a new user is created.
 */
data class UserCreatedEvent(
    override val aggregateId: String,
    override val tenantId: String,
    val email: String,
    val roles: Set<String>
) : BaseDomainEvent(tenantId = tenantId) {
    override val eventType: String = "UserCreated"
    override val aggregateType: String = "User"
}
