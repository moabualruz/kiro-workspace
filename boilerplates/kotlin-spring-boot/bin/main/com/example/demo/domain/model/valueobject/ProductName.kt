package com.example.demo.domain.model.valueobject

/**
 * Value object representing a product name.
 * Validates that the name is not blank and within length constraints.
 */
data class ProductName(val value: String) {
    init {
        require(value.isNotBlank()) { "Product name cannot be blank" }
        require(value.length <= 200) { "Product name cannot exceed 200 characters" }
    }
    
    override fun toString(): String = value
}
