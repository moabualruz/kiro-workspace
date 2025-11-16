package {{package}}.domain.events.examples

import {{package}}.domain.events.BaseDomainEvent
import {{package}}.domain.events.IntegrationEvent
import java.time.Instant
import java.util.UUID

/**
 * Domain event representing inventory being reserved for an order.
 *
 * This event is published when:
 * - Inventory is successfully reserved for an order
 * - Stock is allocated to a specific order
 *
 * Consumers of this event might:
 * - Update order status to "inventory reserved"
 * - Trigger payment processing
 * - Update warehouse management system
 * - Send notification to fulfillment team
 */
data class InventoryReservedEvent(
    override val aggregateId: UUID, // reservationId
    override val tenantId: UUID,
    val orderId: UUID,
    val items: List<ReservedItem>,
    val warehouseId: UUID,
    val expiresAt: Instant,
    override val eventId: UUID = UUID.randomUUID(),
    override val occurredAt: Instant = Instant.now()
) : BaseDomainEvent(), IntegrationEvent {
    override val aggregateType = "Inventory"
    override val eventType = "InventoryReserved"
    override val version = 1

    init {
        require(items.isNotEmpty()) { "Must reserve at least one item" }
        require(expiresAt.isAfter(occurredAt)) { "Expiration must be in the future" }
    }
}

/**
 * Value object representing a reserved inventory item.
 */
data class ReservedItem(
    val productId: UUID,
    val quantity: Int,
    val sku: String
) {
    init {
        require(quantity > 0) { "Quantity must be positive" }
        require(sku.isNotBlank()) { "SKU must not be blank" }
    }
}

/**
 * Domain event representing inventory reservation failure.
 *
 * This event is published when:
 * - Insufficient inventory is available
 * - Product is out of stock
 * - Reservation request fails
 *
 * Consumers of this event might:
 * - Update order status to "inventory unavailable"
 * - Notify customer of out-of-stock items
 * - Trigger backorder process
 * - Cancel order if critical items unavailable
 */
data class InventoryReservationFailedEvent(
    override val aggregateId: UUID, // reservationId
    override val tenantId: UUID,
    val orderId: UUID,
    val unavailableItems: List<UnavailableItem>,
    val reason: String,
    override val eventId: UUID = UUID.randomUUID(),
    override val occurredAt: Instant = Instant.now()
) : BaseDomainEvent(), IntegrationEvent {
    override val aggregateType = "Inventory"
    override val eventType = "InventoryReservationFailed"
    override val version = 1

    init {
        require(unavailableItems.isNotEmpty()) { "Must specify at least one unavailable item" }
        require(reason.isNotBlank()) { "Reason must not be blank" }
    }
}

/**
 * Value object representing an unavailable inventory item.
 */
data class UnavailableItem(
    val productId: UUID,
    val requestedQuantity: Int,
    val availableQuantity: Int,
    val sku: String
) {
    init {
        require(requestedQuantity > 0) { "Requested quantity must be positive" }
        require(availableQuantity >= 0) { "Available quantity must be non-negative" }
        require(sku.isNotBlank()) { "SKU must not be blank" }
    }
}
