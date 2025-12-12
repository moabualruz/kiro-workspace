package com.example.orders.domain

import com.example.shared.events.BaseDomainEvent

/**
 * Domain event published when a new order is created.
 * Can be consumed by other modules (e.g., inventory, notifications).
 */
data class OrderCreatedEvent(
    override val aggregateId: String,
    override val tenantId: String,
    val userId: String,
    val totalAmountCents: Long,
    val currency: String
) : BaseDomainEvent(tenantId = tenantId) {
    override val eventType: String = "OrderCreated"
    override val aggregateType: String = "Order"
}
