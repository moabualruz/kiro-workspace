package com.example.demo.infrastructure.persistence.mapper

import com.example.demo.domain.model.entity.Product
import com.example.demo.domain.model.valueobject.Money
import com.example.demo.domain.model.valueobject.ProductId
import com.example.demo.domain.model.valueobject.ProductName
import com.example.demo.domain.model.valueobject.SKU
import com.example.demo.infrastructure.persistence.entity.ProductJpaEntity

/**
 * Mapper between domain Product and JPA ProductJpaEntity.
 * Handles conversion at the persistence boundary.
 */
object ProductMapper {
    /**
     * Convert domain Product to JPA entity.
     */
    fun toJpaEntity(product: Product): ProductJpaEntity {
        return ProductJpaEntity(
            id = product.id.value,
            name = product.getName().value,
            price = product.getPrice().amount,
            sku = product.sku.value,
            active = product.isActive()
        )
    }
    
    /**
     * Convert JPA entity to domain Product.
     */
    fun toDomain(entity: ProductJpaEntity): Product {
        return Product.reconstitute(
            id = ProductId(entity.id),
            name = ProductName(entity.name),
            price = Money(entity.price),
            sku = SKU(entity.sku),
            active = entity.active
        )
    }
}
