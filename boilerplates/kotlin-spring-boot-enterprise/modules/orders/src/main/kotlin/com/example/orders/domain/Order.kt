package com.example.orders.domain

import com.example.shared.types.Money
import jakarta.persistence.*
import java.time.Instant
import java.util.UUID

/**
 * Order entity representing an order in the orders module.
 * Demonstrates module boundaries and event-driven communication.
 */
@Entity
@Table(
    name = "orders",
    indexes = [
        Index(name = "idx_order_tenant", columnList = "tenant_id"),
        Index(name = "idx_order_user_tenant", columnList = "user_id, tenant_id")
    ]
)
class Order(
    @Id
    val id: String = UUID.randomUUID().toString(),

    @Column(nullable = false)
    val userId: String,

    @Column(nullable = false)
    val tenantId: String,

    @Enumerated(EnumType.STRING)
    @Column(nullable = false)
    var status: OrderStatus = OrderStatus.PENDING,

    @Column(nullable = false)
    var totalAmountCents: Long,

    @Column(nullable = false, length = 3)
    var currency: String = "USD",

    @Column(nullable = false)
    val createdAt: Instant = Instant.now(),

    @Column(nullable = false)
    var updatedAt: Instant = Instant.now()
) {
    fun getTotalAmount(): Money = Money(totalAmountCents, currency)

    fun setTotalAmount(money: Money) {
        totalAmountCents = money.amount
        currency = money.currency
        updatedAt = Instant.now()
    }

    fun updateStatus(newStatus: OrderStatus) {
        status = newStatus
        updatedAt = Instant.now()
    }

    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        if (other !is Order) return false
        return id == other.id
    }

    override fun hashCode(): Int = id.hashCode()
}

enum class OrderStatus {
    PENDING,
    CONFIRMED,
    PROCESSING,
    SHIPPED,
    DELIVERED,
    CANCELLED
}
