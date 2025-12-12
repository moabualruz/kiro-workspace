package com.example.demo.application.dto

import com.example.demo.domain.model.entity.Product
import java.math.BigDecimal

/**
 * Data Transfer Object for Product.
 * Used to transfer product data across boundaries.
 */
data class ProductDto(
    val id: String,
    val name: String,
    val price: BigDecimal,
    val sku: String,
    val active: Boolean
) {
    companion object {
        fun from(product: Product): ProductDto {
            return ProductDto(
                id = product.id.toString(),
                name = product.getName().value,
                price = product.getPrice().amount,
                sku = product.sku.value,
                active = product.isActive()
            )
        }
    }
}
