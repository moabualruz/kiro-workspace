package com.example.demo.application.usecase

import com.example.demo.application.command.UpdateProductCommand
import com.example.demo.application.dto.ProductDto
import com.example.demo.domain.model.valueobject.Money
import com.example.demo.domain.model.valueobject.ProductId
import com.example.demo.domain.model.valueobject.ProductName
import com.example.demo.domain.port.ProductRepository
import org.springframework.stereotype.Service
import org.springframework.transaction.annotation.Transactional

/**
 * Use case for updating an existing product.
 */
@Service
class UpdateProductUseCase(
    private val productRepository: ProductRepository
) {
    @Transactional
    fun execute(command: UpdateProductCommand): ProductDto {
        val productId = ProductId.from(command.id)
        val product = productRepository.findById(productId)
            ?: throw NoSuchElementException("Product with ID ${command.id} not found")
        
        // Update using domain methods
        product.updateName(ProductName(command.name))
        product.updatePrice(Money(command.price))
        
        // Persist changes
        val updatedProduct = productRepository.save(product)
        
        return ProductDto.from(updatedProduct)
    }
}
