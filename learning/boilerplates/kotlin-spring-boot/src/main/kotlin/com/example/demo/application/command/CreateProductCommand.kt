package com.example.demo.application.command

import java.math.BigDecimal

/**
 * Command to create a new product.
 * Immutable command object representing the intent to create a product.
 */
data class CreateProductCommand(
    val name: String,
    val price: BigDecimal,
    val sku: String
)
