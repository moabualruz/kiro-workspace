package com.example.demo.domain.model.valueobject

import java.util.UUID

/**
 * Value object representing a unique product identifier.
 * Immutable and defined by its value.
 */
data class ProductId(val value: UUID) {
    companion object {
        fun generate(): ProductId = ProductId(UUID.randomUUID())
        
        fun from(value: String): ProductId = ProductId(UUID.fromString(value))
    }
    
    override fun toString(): String = value.toString()
}
