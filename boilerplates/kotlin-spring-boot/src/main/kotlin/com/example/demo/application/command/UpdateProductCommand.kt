package com.example.demo.application.command

import java.math.BigDecimal

/**
 * Command to update an existing product.
 */
data class UpdateProductCommand(
    val id: String,
    val name: String,
    val price: BigDecimal
)
