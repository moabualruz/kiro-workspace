package com.example.demo.application.usecase

import com.example.demo.application.dto.ProductDto
import com.example.demo.application.query.GetProductQuery
import com.example.demo.domain.model.valueobject.ProductId
import com.example.demo.domain.port.ProductRepository
import org.springframework.stereotype.Service
import org.springframework.transaction.annotation.Transactional

/**
 * Use case for retrieving a product by ID.
 */
@Service
class GetProductUseCase(
    private val productRepository: ProductRepository
) {
    @Transactional(readOnly = true)
    fun execute(query: GetProductQuery): ProductDto {
        val productId = ProductId.from(query.id)
        val product = productRepository.findById(productId)
            ?: throw NoSuchElementException("Product with ID ${query.id} not found")
        
        return ProductDto.from(product)
    }
}
