package com.example.demo.infrastructure.persistence.repository

import com.example.demo.domain.model.entity.Product
import com.example.demo.domain.model.valueobject.ProductId
import com.example.demo.domain.model.valueobject.SKU
import com.example.demo.domain.port.ProductRepository
import com.example.demo.infrastructure.persistence.mapper.ProductMapper
import org.springframework.stereotype.Repository

/**
 * JPA adapter implementing the ProductRepository port.
 * Translates between domain and persistence layers.
 */
@Repository
class JpaProductRepositoryAdapter(
    private val springDataRepository: SpringDataProductRepository
) : ProductRepository {
    
    override fun save(product: Product): Product {
        val jpaEntity = ProductMapper.toJpaEntity(product)
        val saved = springDataRepository.save(jpaEntity)
        return ProductMapper.toDomain(saved)
    }
    
    override fun findById(id: ProductId): Product? {
        return springDataRepository.findById(id.value)
            .map { ProductMapper.toDomain(it) }
            .orElse(null)
    }
    
    override fun findBySku(sku: SKU): Product? {
        return springDataRepository.findBySku(sku.value)
            ?.let { ProductMapper.toDomain(it) }
    }
    
    override fun findAll(): List<Product> {
        return springDataRepository.findAll()
            .map { ProductMapper.toDomain(it) }
    }
    
    override fun findAllActive(): List<Product> {
        return springDataRepository.findAllActive()
            .map { ProductMapper.toDomain(it) }
    }
    
    override fun deleteById(id: ProductId) {
        springDataRepository.deleteById(id.value)
    }
    
    override fun existsBySku(sku: SKU): Boolean {
        return springDataRepository.existsBySku(sku.value)
    }
}
