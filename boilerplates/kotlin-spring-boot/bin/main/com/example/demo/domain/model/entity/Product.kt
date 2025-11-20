package com.example.demo.domain.model.entity

import com.example.demo.domain.model.valueobject.Money
import com.example.demo.domain.model.valueobject.ProductId
import com.example.demo.domain.model.valueobject.ProductName
import com.example.demo.domain.model.valueobject.SKU

/**
 * Product entity representing a product in the domain.
 * Contains business logic and validation rules.
 */
class Product private constructor(
    val id: ProductId,
    private var name: ProductName,
    private var price: Money,
    val sku: SKU,
    private var active: Boolean = true
) {
    companion object {
        /**
         * Factory method to create a new product.
         */
        fun create(name: ProductName, price: Money, sku: SKU): Product {
            return Product(
                id = ProductId.generate(),
                name = name,
                price = price,
                sku = sku
            )
        }
        
        /**
         * Reconstitute a product from persistence.
         */
        fun reconstitute(
            id: ProductId,
            name: ProductName,
            price: Money,
            sku: SKU,
            active: Boolean
        ): Product {
            return Product(id, name, price, sku, active)
        }
    }
    
    // Getters
    fun getName(): ProductName = name
    fun getPrice(): Money = price
    fun isActive(): Boolean = active
    
    /**
     * Update product name with validation.
     */
    fun updateName(newName: ProductName) {
        require(active) { "Cannot update inactive product" }
        name = newName
    }
    
    /**
     * Update product price with business rules.
     */
    fun updatePrice(newPrice: Money) {
        require(active) { "Cannot update inactive product" }
        require(!newPrice.isLessThan(Money(java.math.BigDecimal.ZERO))) { 
            "Price cannot be negative" 
        }
        price = newPrice
    }
    
    /**
     * Deactivate the product.
     */
    fun deactivate() {
        require(active) { "Product is already inactive" }
        active = false
    }
    
    /**
     * Activate the product.
     */
    fun activate() {
        require(!active) { "Product is already active" }
        active = true
    }
    
    /**
     * Apply a discount to the product price.
     */
    fun applyDiscount(discountPercentage: Int) {
        require(active) { "Cannot apply discount to inactive product" }
        require(discountPercentage in 1..100) { 
            "Discount percentage must be between 1 and 100" 
        }
        
        val discountMultiplier = (100 - discountPercentage).toBigDecimal() / 100.toBigDecimal()
        val newAmount = price.amount * discountMultiplier
        price = Money(newAmount)
    }
    
    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        if (other !is Product) return false
        return id == other.id
    }
    
    override fun hashCode(): Int = id.hashCode()
    
    override fun toString(): String {
        return "Product(id=$id, name=$name, price=$price, sku=$sku, active=$active)"
    }
}
