package com.example.demo.infrastructure.persistence.entity

import jakarta.persistence.*
import java.math.BigDecimal
import java.util.UUID

/**
 * JPA entity for Product persistence.
 * Separate from domain entity to maintain clean architecture.
 */
@Entity
@Table(name = "products")
class ProductJpaEntity(
    @Id
    @Column(name = "id", columnDefinition = "UUID")
    var id: UUID,
    
    @Column(name = "name", nullable = false, length = 200)
    var name: String,
    
    @Column(name = "price", nullable = false, precision = 19, scale = 2)
    var price: BigDecimal,
    
    @Column(name = "sku", nullable = false, unique = true, length = 50)
    var sku: String,
    
    @Column(name = "active", nullable = false)
    var active: Boolean = true
)
