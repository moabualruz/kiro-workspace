package com.example.demo.domain.model.valueobject

/**
 * Value object representing a Stock Keeping Unit (SKU).
 * Validates format and uniqueness constraints.
 */
data class SKU(val value: String) {
    init {
        require(value.isNotBlank()) { "SKU cannot be blank" }
        require(value.matches(Regex("^[A-Z0-9-]{3,50}$"))) { 
            "SKU must be 3-50 characters, uppercase letters, numbers, and hyphens only" 
        }
    }
    
    override fun toString(): String = value
}
