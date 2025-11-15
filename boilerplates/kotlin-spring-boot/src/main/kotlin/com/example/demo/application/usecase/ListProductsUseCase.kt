package com.example.demo.application.usecase

import com.example.demo.application.dto.ProductDto
import com.example.demo.domain.port.ProductRepository
import org.springframework.stereotype.Service
import org.springframework.transaction.annotation.Transactional

/**
 * Use case for listing all products.
 */
@Service
class ListProductsUseCase(
    private val productRepository: ProductRepository
) {
    @Transactional(readOnly = true)
    fun execute(): List<ProductDto> {
        return productRepository.findAll()
            .map { ProductDto.from(it) }
    }
}
