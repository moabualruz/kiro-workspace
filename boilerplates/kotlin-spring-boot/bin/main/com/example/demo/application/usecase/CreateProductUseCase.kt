package com.example.demo.application.usecase

import com.example.demo.application.command.CreateProductCommand
import com.example.demo.application.dto.ProductDto
import com.example.demo.domain.model.entity.Product
import com.example.demo.domain.model.valueobject.Money
import com.example.demo.domain.model.valueobject.ProductName
import com.example.demo.domain.model.valueobject.SKU
import com.example.demo.domain.port.ProductRepository
import org.springframework.stereotype.Service
import org.springframework.transaction.annotation.Transactional

/**
 * Use case for creating a new product.
 * Orchestrates domain logic and persistence.
 */
@Service
class CreateProductUseCase(
    private val productRepository: ProductRepository
) {
    @Transactional
    fun execute(command: CreateProductCommand): ProductDto {
        // Validate SKU uniqueness
        val sku = SKU(command.sku)
        if (productRepository.existsBySku(sku)) {
            throw IllegalArgumentException("Product with SKU ${command.sku} already exists")
        }
        
        // Create domain entity
        val product = Product.create(
            name = ProductName(command.name),
            price = Money(command.price),
            sku = sku
        )
        
        // Persist
        val savedProduct = productRepository.save(product)
        
        // Return DTO
        return ProductDto.from(savedProduct)
    }
}
