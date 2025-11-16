package com.example.shared.types

import jakarta.validation.constraints.Email
import jakarta.validation.constraints.NotBlank

/**
 * Email value object with validation.
 */
@JvmInline
value class EmailAddress(@Email @NotBlank val value: String) {
    init {
        require(value.isNotBlank()) { "Email cannot be blank" }
        require(value.matches(Regex("^[A-Za-z0-9+_.-]+@[A-Za-z0-9.-]+\\.[A-Za-z]{2,}$"))) {
            "Invalid email format"
        }
    }

    override fun toString(): String = value
}

/**
 * Phone number value object with basic validation.
 */
@JvmInline
value class PhoneNumber(@NotBlank val value: String) {
    init {
        require(value.isNotBlank()) { "Phone number cannot be blank" }
    }

    override fun toString(): String = value
}

/**
 * Money value object for currency amounts.
 */
data class Money(
    val amount: Long, // Store as cents/smallest unit to avoid floating point issues
    val currency: String = "USD"
) {
    init {
        require(amount >= 0) { "Amount cannot be negative" }
        require(currency.length == 3) { "Currency must be 3-letter ISO code" }
    }

    operator fun plus(other: Money): Money {
        require(currency == other.currency) { "Cannot add different currencies" }
        return Money(amount + other.amount, currency)
    }

    operator fun minus(other: Money): Money {
        require(currency == other.currency) { "Cannot subtract different currencies" }
        return Money(amount - other.amount, currency)
    }

    fun toDecimal(): Double = amount / 100.0
}
