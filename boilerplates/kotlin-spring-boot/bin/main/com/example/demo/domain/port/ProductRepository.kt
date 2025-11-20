package com.example.demo.domain.port

import com.example.demo.domain.model.entity.Product
import com.example.demo.domain.model.valueobject.ProductId
import com.example.demo.domain.model.valueobject.SKU

/**
 * Repository port (interface) for Product aggregate.
 * Defines the contract for persistence operations.
 * Implemented by infrastructure layer.
 */
interface ProductRepository {
    /**
     * Save a product (create or update).
     */
    fun save(product: Product): Product
    
    /**
     * Find a product by its ID.
     */
    fun findById(id: ProductId): Product?
    
    /**
     * Find a product by its SKU.
     */
    fun findBySku(sku: SKU): Product?
    
    /**
     * Find all products.
     */
    fun findAll(): List<Product>
    
    /**
     * Find all active products.
     */
    fun findAllActive(): List<Product>
    
    /**
     * Delete a product by its ID.
     */
    fun deleteById(id: ProductId)
    
    /**
     * Check if a product exists by SKU.
     */
    fun existsBySku(sku: SKU): Boolean
}
