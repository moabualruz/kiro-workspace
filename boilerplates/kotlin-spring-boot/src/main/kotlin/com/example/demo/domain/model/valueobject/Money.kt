package com.example.demo.domain.model.valueobject

import java.math.BigDecimal

/**
 * Value object representing a monetary amount.
 * Validates that the amount is non-negative.
 */
data class Money(val amount: BigDecimal) {
    init {
        require(amount >= BigDecimal.ZERO) { "Money amount cannot be negative" }
    }
    
    operator fun plus(other: Money): Money = Money(amount + other.amount)
    
    operator fun minus(other: Money): Money = Money(amount - other.amount)
    
    operator fun times(multiplier: Int): Money = Money(amount * multiplier.toBigDecimal())
    
    fun isGreaterThan(other: Money): Boolean = amount > other.amount
    
    fun isLessThan(other: Money): Boolean = amount < other.amount
    
    override fun toString(): String = amount.toString()
}
