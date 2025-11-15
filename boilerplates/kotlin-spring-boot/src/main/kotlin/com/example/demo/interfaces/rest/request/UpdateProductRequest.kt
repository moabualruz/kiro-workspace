package com.example.demo.interfaces.rest.request

import jakarta.validation.constraints.DecimalMin
import jakarta.validation.constraints.NotBlank
import jakarta.validation.constraints.Size
import java.math.BigDecimal

/**
 * Request DTO for updating a product.
 */
data class UpdateProductRequest(
    @field:NotBlank(message = "Product name is required")
    @field:Size(max = 200, message = "Product name cannot exceed 200 characters")
    val name: String,
    
    @field:DecimalMin(value = "0.0", inclusive = true, message = "Price must be non-negative")
    val price: BigDecimal
)
