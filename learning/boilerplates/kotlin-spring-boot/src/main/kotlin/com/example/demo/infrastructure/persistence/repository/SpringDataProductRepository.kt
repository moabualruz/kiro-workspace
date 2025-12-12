package com.example.demo.infrastructure.persistence.repository

import com.example.demo.infrastructure.persistence.entity.ProductJpaEntity
import org.springframework.data.jpa.repository.JpaRepository
import org.springframework.data.jpa.repository.Query
import java.util.UUID

/**
 * Spring Data JPA repository interface.
 * Provides basic CRUD operations and custom queries.
 */
interface SpringDataProductRepository : JpaRepository<ProductJpaEntity, UUID> {
    fun findBySku(sku: String): ProductJpaEntity?
    
    fun existsBySku(sku: String): Boolean
    
    @Query("SELECT p FROM ProductJpaEntity p WHERE p.active = true")
    fun findAllActive(): List<ProductJpaEntity>
}
