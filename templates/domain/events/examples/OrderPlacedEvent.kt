package {{package}}.domain.events.examples

import {{package}}.domain.events.BaseDomainEvent
import {{package}}.domain.events.IntegrationEvent
import java.math.BigDecimal
import java.time.Instant
import java.util.UUID

/**
 * Domain event representing an order being placed by a customer.
 *
 * This event is published when:
 * - A customer completes checkout
 * - An order is created via API
 * - An admin places an order on behalf of a customer
 *
 * Consumers of this event might:
 * - Reserve inventory
 * - Process payment
 * - Send order confirmation email
 * - Update analytics/reporting
 * - Trigger fulfillment workflow
 */
data class OrderPlacedEvent(
    override val aggregateId: UUID, // orderId
    override val tenantId: UUID,
    val customerId: UUID,
    val orderNumber: String,
    val items: List<OrderItem>,
    val totalAmount: BigDecimal,
    val currency: String,
    val shippingAddress: Address,
    val billingAddress: Address,
    override val eventId: UUID = UUID.randomUUID(),
    override val occurredAt: Instant = Instant.now()
) : BaseDomainEvent(), IntegrationEvent {
    override val aggregateType = "Order"
    override val eventType = "OrderPlaced"
    override val version = 1

    init {
        require(orderNumber.isNotBlank()) { "Order number must not be blank" }
        require(items.isNotEmpty()) { "Order must have at least one item" }
        require(totalAmount > BigDecimal.ZERO) { "Total amount must be positive" }
        require(currency.isNotBlank()) { "Currency must not be blank" }
    }
}

/**
 * Value object representing an order item.
 * Embedded within OrderPlacedEvent.
 */
data class OrderItem(
    val productId: UUID,
    val productName: String,
    val quantity: Int,
    val unitPrice: BigDecimal,
    val totalPrice: BigDecimal
) {
    init {
        require(quantity > 0) { "Quantity must be positive" }
        require(unitPrice >= BigDecimal.ZERO) { "Unit price must be non-negative" }
        require(totalPrice >= BigDecimal.ZERO) { "Total price must be non-negative" }
    }
}

/**
 * Value object representing an address.
 * Embedded within OrderPlacedEvent.
 */
data class Address(
    val street: String,
    val city: String,
    val state: String,
    val postalCode: String,
    val country: String
) {
    init {
        require(street.isNotBlank()) { "Street must not be blank" }
        require(city.isNotBlank()) { "City must not be blank" }
        require(postalCode.isNotBlank()) { "Postal code must not be blank" }
        require(country.isNotBlank()) { "Country must not be blank" }
    }
}
