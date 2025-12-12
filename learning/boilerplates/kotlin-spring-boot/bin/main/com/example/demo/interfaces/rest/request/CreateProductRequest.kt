package com.example.demo.interfaces.rest.request

import jakarta.validation.constraints.DecimalMin
import jakarta.validation.constraints.NotBlank
import jakarta.validation.constraints.Pattern
import jakarta.validation.constraints.Size
import java.math.BigDecimal

/**
 * Request DTO for creating a product.
 * Validates input at the API boundary.
 */
data class CreateProductRequest(
    @field:NotBlank(message = "Product name is required")
    @field:Size(max = 200, message = "Product name cannot exceed 200 characters")
    val name: String,
    
    @field:DecimalMin(value = "0.0", inclusive = true, message = "Price must be non-negative")
    val price: BigDecimal,
    
    @field:NotBlank(message = "SKU is required")
    @field:Pattern(
        regexp = "^[A-Z0-9-]{3,50}$",
        message = "SKU must be 3-50 characters, uppercase letters, numbers, and hyphens only"
    )
    val sku: String
)
