package {{package}}.domain.events.examples

import {{package}}.domain.events.BaseDomainEvent
import {{package}}.domain.events.IntegrationEvent
import java.math.BigDecimal
import java.time.Instant
import java.util.UUID

/**
 * Domain event representing a successful payment processing.
 *
 * This event is published when:
 * - A payment is successfully charged
 * - A payment authorization is captured
 * - A refund is processed
 *
 * Consumers of this event might:
 * - Update order status to "paid"
 * - Trigger fulfillment process
 * - Send payment confirmation email
 * - Update accounting/financial records
 * - Generate invoice
 */
data class PaymentProcessedEvent(
    override val aggregateId: UUID, // paymentId
    override val tenantId: UUID,
    val orderId: UUID,
    val customerId: UUID,
    val amount: BigDecimal,
    val currency: String,
    val paymentMethod: PaymentMethod,
    val transactionId: String,
    val status: PaymentStatus,
    override val eventId: UUID = UUID.randomUUID(),
    override val occurredAt: Instant = Instant.now()
) : BaseDomainEvent(), IntegrationEvent {
    override val aggregateType = "Payment"
    override val eventType = "PaymentProcessed"
    override val version = 1

    init {
        require(amount > BigDecimal.ZERO) { "Amount must be positive" }
        require(currency.isNotBlank()) { "Currency must not be blank" }
        require(transactionId.isNotBlank()) { "Transaction ID must not be blank" }
    }
}

/**
 * Enum representing payment methods.
 */
enum class PaymentMethod {
    CREDIT_CARD,
    DEBIT_CARD,
    PAYPAL,
    BANK_TRANSFER,
    CRYPTOCURRENCY,
    WALLET
}

/**
 * Enum representing payment status.
 */
enum class PaymentStatus {
    AUTHORIZED,
    CAPTURED,
    REFUNDED,
    FAILED,
    CANCELLED
}

/**
 * Domain event representing a failed payment attempt.
 *
 * This event is published when:
 * - A payment authorization fails
 * - A payment capture fails
 * - A payment is declined by the payment processor
 *
 * Consumers of this event might:
 * - Notify customer of payment failure
 * - Update order status to "payment failed"
 * - Trigger retry logic
 * - Log for fraud detection
 */
data class PaymentFailedEvent(
    override val aggregateId: UUID, // paymentId
    override val tenantId: UUID,
    val orderId: UUID,
    val customerId: UUID,
    val amount: BigDecimal,
    val currency: String,
    val paymentMethod: PaymentMethod,
    val failureReason: String,
    val errorCode: String?,
    override val eventId: UUID = UUID.randomUUID(),
    override val occurredAt: Instant = Instant.now()
) : BaseDomainEvent(), IntegrationEvent {
    override val aggregateType = "Payment"
    override val eventType = "PaymentFailed"
    override val version = 1

    init {
        require(amount > BigDecimal.ZERO) { "Amount must be positive" }
        require(currency.isNotBlank()) { "Currency must not be blank" }
        require(failureReason.isNotBlank()) { "Failure reason must not be blank" }
    }
}
