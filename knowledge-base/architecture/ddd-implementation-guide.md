# Domain-Driven Design (DDD) Implementation Guide

## Overview

This guide provides practical instructions for implementing Domain-Driven Design tactical patterns in real-world applications. It covers identifying bounded contexts, modeling aggregates, implementing repositories, domain events, and maintaining ubiquitous language across multiple technologies.

## Table of Contents

1. [Strategic Design](#strategic-design)
2. [Identifying Bounded Contexts](#identifying-bounded-contexts)
3. [Modeling Aggregates](#modeling-aggregates)
4. [Implementing Repositories](#implementing-repositories)
5. [Domain Events](#domain-events)
6. [Anti-Corruption Layers](#anti-corruption-layers)
7. [Context Mapping](#context-mapping)
8. [Ubiquitous Language](#ubiquitous-language)

## Strategic Design

### What is a Bounded Context?

A bounded context is an explicit boundary within which a domain model is defined and applicable. The same term can have different meanings in different contexts.

**Example: "Customer" in E-Commerce**

```
┌─────────────────────────┐     ┌─────────────────────────┐
│   Sales Context         │     │   Shipping Context      │
│                         │     │                         │
│  Customer:              │     │  Customer:              │
│  - customerId           │     │  - customerId           │
│  - email                │     │  - shippingAddress      │
│  - loyaltyPoints        │     │  - deliveryPreferences  │
│  - purchaseHistory      │     │  - contactPhone         │
│                         │     │                         │
└─────────────────────────┘     └─────────────────────────┘
```

Different contexts, different models, same term.

## Identifying Bounded Contexts

### Step 1: Event Storming

Gather domain experts and developers to map out domain events.

**Process:**

1. **Identify Domain Events** (orange sticky notes)
   - OrderPlaced
   - PaymentProcessed
   - ItemShipped
   - CustomerRegistered

2. **Identify Commands** (blue sticky notes)
   - PlaceOrder
   - ProcessPayment
   - ShipItem
   - RegisterCustomer

3. **Identify Aggregates** (yellow sticky notes)
   - Order
   - Payment
   - Shipment
   - Customer

4. **Group by Context** (draw boundaries)
   - Sales Context: Order, Customer (buyer perspective)
   - Payment Context: Payment, Transaction
   - Fulfillment Context: Shipment, Inventory

### Step 2: Look for Language Boundaries

Different teams using different terminology indicates context boundaries.

**Example:**

- **Sales team** talks about "customers" and "orders"
- **Warehouse team** talks about "shipments" and "inventory"
- **Accounting team** talks about "invoices" and "payments"

Each represents a potential bounded context.

### Step 3: Identify Organizational Boundaries

Team structure often reflects natural context boundaries.

```
Company Structure:
├── Sales Department → Sales Context
├── Logistics Department → Fulfillment Context
├── Finance Department → Billing Context
└── Customer Service → Support Context
```

### Step 4: Define Context Boundaries

Document each bounded context:

```markdown
# Sales Context

**Responsibility**: Managing customer orders and sales processes

**Core Concepts**:
- Customer (buyer with purchase history)
- Order (collection of items to purchase)
- Product (item for sale)
- ShoppingCart

**Ubiquitous Language**:
- "Place Order" - customer commits to purchase
- "Order Total" - sum of all items plus tax
- "Loyalty Points" - rewards for purchases

**External Dependencies**:
- Payment Context (for payment processing)
- Fulfillment Context (for shipping)
```

## Modeling Aggregates

### What is an Aggregate?

An aggregate is a cluster of domain objects treated as a single unit for data changes. It has:

- **Aggregate Root**: The only entity accessible from outside
- **Consistency Boundary**: All invariants enforced within the aggregate
- **Transaction Boundary**: Changes are atomic

### Design Rules

1. **Reference other aggregates by ID only**
2. **Keep aggregates small**
3. **Enforce invariants within aggregate boundaries**
4. **Use eventual consistency between aggregates**

### Example: Order Aggregate

**Kotlin Implementation:**

```kotlin
// domain/aggregates/Order.kt
package com.example.domain.aggregates

import com.example.domain.valueobjects.*
import com.example.domain.entities.OrderItem
import com.example.domain.events.OrderPlacedEvent
import java.time.Instant

class Order private constructor(
    val id: OrderId,
    val customerId: CustomerId, // Reference by ID, not full Customer object
    private val items: MutableList<OrderItem>,
    var status: OrderStatus,
    val createdAt: Instant,
    private var version: Long = 0
) {
    private val domainEvents = mutableListOf<DomainEvent>()
    
    companion object {
        fun create(customerId: CustomerId, items: List<OrderItem>): Order {
            // Enforce invariants
            require(items.isNotEmpty()) { "Order must contain at least one item" }
            require(items.all { it.quantity.value > 0 }) { "All items must have positive quantity" }
            
            val order = Order(
                id = OrderId.generate(),
                customerId = customerId,
                items = items.toMutableList(),
                status = OrderStatus.PENDING,
                createdAt = Instant.now()
            )
            
            order.addDomainEvent(OrderPlacedEvent(order.id, customerId, Instant.now()))
            return order
        }
    }
    
    // Aggregate root controls all modifications
    fun addItem(item: OrderItem) {
        require(status == OrderStatus.PENDING) { "Cannot modify order in status $status" }
        require(item.quantity.value > 0) { "Quantity must be positive" }
        
        items.add(item)
    }
    
    fun removeItem(itemId: OrderItemId) {
        require(status == OrderStatus.PENDING) { "Cannot modify order in status $status" }
        
        val removed = items.removeIf { it.id == itemId }
        require(removed) { "Item not found in order" }
        require(items.isNotEmpty()) { "Order must contain at least one item" }
    }
    
    fun confirm() {
        require(status == OrderStatus.PENDING) { "Order already confirmed" }
        require(items.isNotEmpty()) { "Cannot confirm empty order" }
        
        status = OrderStatus.CONFIRMED
        addDomainEvent(OrderConfirmedEvent(id, Instant.now()))
    }
    
    fun cancel(reason: String) {
        require(status != OrderStatus.SHIPPED) { "Cannot cancel shipped order" }
        
        status = OrderStatus.CANCELLED
        addDomainEvent(OrderCancelledEvent(id, reason, Instant.now()))
    }
    
    // Calculated properties
    fun totalAmount(): Money {
        return items.fold(Money.zero()) { acc, item -> acc + item.totalPrice() }
    }
    
    fun itemCount(): Int = items.sumOf { it.quantity.value }
    
    // Expose read-only view
    fun getItems(): List<OrderItem> = items.toList()
    
    // Domain events management
    fun getDomainEvents(): List<DomainEvent> = domainEvents.toList()
    fun clearDomainEvents() = domainEvents.clear()
    
    private fun addDomainEvent(event: DomainEvent) {
        domainEvents.add(event)
    }
}

// OrderItem is an entity within the aggregate
data class OrderItem(
    val id: OrderItemId,
    val productId: ProductId, // Reference by ID
    val quantity: Quantity,
    val unitPrice: Money
) {
    fun totalPrice(): Money = unitPrice * quantity.value
}
```

**TypeScript Implementation:**

```typescript
// domain/aggregates/Order.ts
import { OrderId, CustomerId, Money, OrderStatus, Quantity } from '../value-objects';
import { OrderItem, OrderItemId } from '../entities/OrderItem';
import { DomainEvent, OrderPlacedEvent, OrderConfirmedEvent } from '../events';

export class Order {
    private domainEvents: DomainEvent[] = [];
    
    private constructor(
        public readonly id: OrderId,
        public readonly customerId: CustomerId,
        private items: OrderItem[],
        public status: OrderStatus,
        public readonly createdAt: Date,
        private version: number = 0
    ) {}
    
    static create(customerId: CustomerId, items: OrderItem[]): Order {
        // Enforce invariants
        if (items.length === 0) {
            throw new Error('Order must contain at least one item');
        }
        
        if (items.some(item => item.quantity.value <= 0)) {
            throw new Error('All items must have positive quantity');
        }
        
        const order = new Order(
            OrderId.generate(),
            customerId,
            [...items],
            OrderStatus.PENDING,
            new Date(),
            0
        );
        
        order.addDomainEvent(new OrderPlacedEvent(order.id, customerId, new Date()));
        return order;
    }
    
    addItem(item: OrderItem): void {
        if (this.status !== OrderStatus.PENDING) {
            throw new Error(`Cannot modify order in status ${this.status}`);
        }
        
        if (item.quantity.value <= 0) {
            throw new Error('Quantity must be positive');
        }
        
        this.items.push(item);
    }
    
    removeItem(itemId: OrderItemId): void {
        if (this.status !== OrderStatus.PENDING) {
            throw new Error(`Cannot modify order in status ${this.status}`);
        }
        
        const initialLength = this.items.length;
        this.items = this.items.filter(item => !item.id.equals(itemId));
        
        if (this.items.length === initialLength) {
            throw new Error('Item not found in order');
        }
        
        if (this.items.length === 0) {
            throw new Error('Order must contain at least one item');
        }
    }
    
    confirm(): void {
        if (this.status !== OrderStatus.PENDING) {
            throw new Error('Order already confirmed');
        }
        
        if (this.items.length === 0) {
            throw new Error('Cannot confirm empty order');
        }
        
        this.status = OrderStatus.CONFIRMED;
        this.addDomainEvent(new OrderConfirmedEvent(this.id, new Date()));
    }
    
    totalAmount(): Money {
        return this.items.reduce(
            (acc, item) => acc.add(item.totalPrice()),
            Money.zero()
        );
    }
    
    itemCount(): number {
        return this.items.reduce((acc, item) => acc + item.quantity.value, 0);
    }
    
    getItems(): readonly OrderItem[] {
        return [...this.items];
    }
    
    getDomainEvents(): readonly DomainEvent[] {
        return [...this.domainEvents];
    }
    
    clearDomainEvents(): void {
        this.domainEvents = [];
    }
    
    private addDomainEvent(event: DomainEvent): void {
        this.domainEvents.push(event);
    }
}
```

### Aggregate Design Guidelines

**1. Keep Aggregates Small**

```kotlin
// ❌ Too large - includes everything
class Order(
    val id: OrderId,
    val customer: Customer, // Full customer object
    val items: List<OrderItem>,
    val payment: Payment, // Full payment object
    val shipment: Shipment, // Full shipment object
    val invoice: Invoice // Full invoice object
)

// ✅ Small and focused
class Order(
    val id: OrderId,
    val customerId: CustomerId, // Just the ID
    val items: List<OrderItem>,
    val status: OrderStatus
)
```

**2. Reference Other Aggregates by ID**

```kotlin
// ❌ Direct reference to another aggregate
class Order(
    val customer: Customer // Aggregate reference
)

// ✅ Reference by ID
class Order(
    val customerId: CustomerId // Value object ID
)
```

**3. Enforce Invariants**

```kotlin
class Order {
    fun addItem(item: OrderItem) {
        // ✅ Enforce business rules
        require(status == OrderStatus.PENDING) { "Cannot modify confirmed order" }
        require(item.quantity.value > 0) { "Quantity must be positive" }
        require(items.size < MAX_ITEMS) { "Order cannot exceed $MAX_ITEMS items" }
        
        items.add(item)
    }
}
```

## Implementing Repositories

### Repository Pattern in DDD

Repositories provide collection-like access to aggregates.

**Key Principles:**

1. One repository per aggregate root
2. Repository interface in domain layer
3. Implementation in infrastructure layer
4. Work with aggregate roots, not entities

### Repository Interface

**Kotlin:**

```kotlin
// domain/repositories/OrderRepository.kt
package com.example.domain.repositories

import com.example.domain.aggregates.Order
import com.example.domain.valueobjects.OrderId
import com.example.domain.valueobjects.CustomerId

interface OrderRepository {
    suspend fun save(order: Order): Order
    suspend fun findById(id: OrderId): Order?
    suspend fun findByCustomerId(customerId: CustomerId): List<Order>
    suspend fun delete(id: OrderId)
    
    // Query methods based on domain needs
    suspend fun findPendingOrders(): List<Order>
    suspend fun findOrdersCreatedAfter(date: Instant): List<Order>
}
```

**Python:**

```python
# domain/repositories/order_repository.py
from abc import ABC, abstractmethod
from typing import Optional, List
from datetime import datetime
from domain.aggregates.order import Order
from domain.value_objects.order_id import OrderId
from domain.value_objects.customer_id import CustomerId

class OrderRepository(ABC):
    @abstractmethod
    async def save(self, order: Order) -> Order:
        """Save an order aggregate."""
        pass
    
    @abstractmethod
    async def find_by_id(self, order_id: OrderId) -> Optional[Order]:
        """Find an order by its ID."""
        pass
    
    @abstractmethod
    async def find_by_customer_id(self, customer_id: CustomerId) -> List[Order]:
        """Find all orders for a customer."""
        pass
    
    @abstractmethod
    async def delete(self, order_id: OrderId) -> None:
        """Delete an order."""
        pass
    
    @abstractmethod
    async def find_pending_orders(self) -> List[Order]:
        """Find all pending orders."""
        pass
```

### Repository Implementation

**Kotlin with JPA:**

```kotlin
// infrastructure/persistence/JpaOrderRepository.kt
package com.example.infrastructure.persistence

import com.example.domain.aggregates.Order
import com.example.domain.repositories.OrderRepository
import com.example.domain.valueobjects.OrderId
import com.example.domain.valueobjects.CustomerId
import com.example.infrastructure.persistence.jpa.OrderJpaRepository
import com.example.infrastructure.persistence.mappers.OrderMapper
import org.springframework.stereotype.Repository
import org.springframework.transaction.annotation.Transactional

@Repository
@Transactional
class JpaOrderRepositoryAdapter(
    private val jpaRepository: OrderJpaRepository,
    private val mapper: OrderMapper
) : OrderRepository {
    
    override suspend fun save(order: Order): Order {
        // Map domain aggregate to persistence entity
        val entity = mapper.toEntity(order)
        
        // Save with all child entities (OrderItems)
        val saved = jpaRepository.save(entity)
        
        // Map back to domain aggregate
        return mapper.toDomain(saved)
    }
    
    override suspend fun findById(id: OrderId): Order? {
        return jpaRepository.findById(id.value)
            .map { mapper.toDomain(it) }
            .orElse(null)
    }
    
    override suspend fun findByCustomerId(customerId: CustomerId): List<Order> {
        return jpaRepository.findByCustomerId(customerId.value)
            .map { mapper.toDomain(it) }
    }
    
    override suspend fun delete(id: OrderId) {
        jpaRepository.deleteById(id.value)
    }
    
    override suspend fun findPendingOrders(): List<Order> {
        return jpaRepository.findByStatus("PENDING")
            .map { mapper.toDomain(it) }
    }
    
    override suspend fun findOrdersCreatedAfter(date: Instant): List<Order> {
        return jpaRepository.findByCreatedAtAfter(date)
            .map { mapper.toDomain(it) }
    }
}
```

### Mapper Pattern

Separate domain model from persistence model:

```kotlin
// infrastructure/persistence/mappers/OrderMapper.kt
package com.example.infrastructure.persistence.mappers

import com.example.domain.aggregates.Order
import com.example.domain.entities.OrderItem
import com.example.infrastructure.persistence.entities.OrderEntity
import com.example.infrastructure.persistence.entities.OrderItemEntity
import org.springframework.stereotype.Component

@Component
class OrderMapper {
    
    fun toEntity(order: Order): OrderEntity {
        return OrderEntity(
            id = order.id.value,
            customerId = order.customerId.value,
            status = order.status.name,
            createdAt = order.createdAt,
            items = order.getItems().map { toItemEntity(it, order.id.value) }
        )
    }
    
    fun toDomain(entity: OrderEntity): Order {
        // Reconstruct aggregate from persistence
        return Order.reconstitute(
            id = OrderId(entity.id),
            customerId = CustomerId(entity.customerId),
            items = entity.items.map { toItemDomain(it) },
            status = OrderStatus.valueOf(entity.status),
            createdAt = entity.createdAt
        )
    }
    
    private fun toItemEntity(item: OrderItem, orderId: String): OrderItemEntity {
        return OrderItemEntity(
            id = item.id.value,
            orderId = orderId,
            productId = item.productId.value,
            quantity = item.quantity.value,
            unitPrice = item.unitPrice.amount
        )
    }
    
    private fun toItemDomain(entity: OrderItemEntity): OrderItem {
        return OrderItem(
            id = OrderItemId(entity.id),
            productId = ProductId(entity.productId),
            quantity = Quantity(entity.quantity),
            unitPrice = Money(entity.unitPrice)
        )
    }
}
```

## Domain Events

### What are Domain Events?

Domain events represent something significant that happened in the domain.

**Characteristics:**

- Immutable
- Past tense naming (OrderPlaced, PaymentProcessed)
- Contain relevant data
- Published after aggregate state change

### Implementing Domain Events

**Kotlin:**

```kotlin
// domain/events/DomainEvent.kt
package com.example.domain.events

import java.time.Instant
import java.util.UUID

interface DomainEvent {
    val eventId: String
    val occurredAt: Instant
}

// domain/events/OrderPlacedEvent.kt
data class OrderPlacedEvent(
    val orderId: OrderId,
    val customerId: CustomerId,
    override val occurredAt: Instant,
    override val eventId: String = UUID.randomUUID().toString()
) : DomainEvent

// domain/events/OrderConfirmedEvent.kt
data class OrderConfirmedEvent(
    val orderId: OrderId,
    override val occurredAt: Instant,
    override val eventId: String = UUID.randomUUID().toString()
) : DomainEvent

// domain/events/OrderCancelledEvent.kt
data class OrderCancelledEvent(
    val orderId: OrderId,
    val reason: String,
    override val occurredAt: Instant,
    override val eventId: String = UUID.randomUUID().toString()
) : DomainEvent
```

### Publishing Domain Events

**In Use Case:**

```kotlin
// application/usecases/PlaceOrderUseCase.kt
class PlaceOrderUseCase(
    private val orderRepository: OrderRepository,
    private val eventPublisher: EventPublisher
) {
    suspend fun execute(request: PlaceOrderRequest): OrderResponse {
        // 1. Create aggregate
        val order = Order.create(
            customerId = CustomerId(request.customerId),
            items = request.items.map { it.toDomainModel() }
        )
        
        // 2. Save aggregate
        val savedOrder = orderRepository.save(order)
        
        // 3. Publish domain events
        savedOrder.getDomainEvents().forEach { event ->
            eventPublisher.publish(event)
        }
        savedOrder.clearDomainEvents()
        
        // 4. Return response
        return OrderResponse.fromDomain(savedOrder)
    }
}
```

### Event Handlers

**Kotlin:**

```kotlin
// application/eventhandlers/OrderEventHandler.kt
package com.example.application.eventhandlers

import com.example.domain.events.OrderPlacedEvent
import com.example.application.ports.EmailService
import org.springframework.context.event.EventListener
import org.springframework.stereotype.Component

@Component
class OrderEventHandler(
    private val emailService: EmailService
) {
    
    @EventListener
    suspend fun handleOrderPlaced(event: OrderPlacedEvent) {
        // Send confirmation email
        emailService.sendOrderConfirmation(
            customerId = event.customerId,
            orderId = event.orderId
        )
    }
}
```

## Anti-Corruption Layers

### Purpose

Protect your domain model from external systems with different models.

### Implementation

**Scenario**: Integrating with legacy payment system

```kotlin
// domain/ports/PaymentGateway.kt (Your domain interface)
interface PaymentGateway {
    suspend fun processPayment(
        orderId: OrderId,
        amount: Money,
        paymentMethod: PaymentMethod
    ): PaymentResult
}

// infrastructure/payment/LegacyPaymentAdapter.kt (Anti-corruption layer)
class LegacyPaymentAdapter(
    private val legacyClient: LegacyPaymentClient
) : PaymentGateway {
    
    override suspend fun processPayment(
        orderId: OrderId,
        amount: Money,
        paymentMethod: PaymentMethod
    ): PaymentResult {
        // Translate from your domain model to legacy system model
        val legacyRequest = LegacyPaymentRequest(
            transactionId = orderId.value,
            amountInCents = (amount.amount * 100).toInt(),
            currency = amount.currency.code,
            cardNumber = when (paymentMethod) {
                is CreditCard -> paymentMethod.number
                else -> throw IllegalArgumentException("Unsupported payment method")
            }
        )
        
        // Call legacy system
        val legacyResponse = legacyClient.charge(legacyRequest)
        
        // Translate back to your domain model
        return when (legacyResponse.status) {
            "SUCCESS" -> PaymentResult.Success(
                transactionId = TransactionId(legacyResponse.txnId)
            )
            "FAILED" -> PaymentResult.Failed(
                reason = legacyResponse.errorMessage
            )
            else -> PaymentResult.Pending
        }
    }
}
```

## Context Mapping

### Types of Relationships

**1. Shared Kernel**

Two contexts share a subset of the domain model.

```
┌─────────────────┐     ┌─────────────────┐
│  Sales Context  │     │ Billing Context │
│                 │     │                 │
│  ┌───────────┐  │     │  ┌───────────┐  │
│  │  Shared   │◄─┼─────┼─►│  Shared   │  │
│  │  Kernel   │  │     │  │  Kernel   │  │
│  └───────────┘  │     │  └───────────┘  │
└─────────────────┘     └─────────────────┘
```

**2. Customer-Supplier**

Downstream context depends on upstream context.

```
┌─────────────────┐
│  Upstream       │
│  (Supplier)     │
└────────┬────────┘
         │ Provides API
         ▼
┌─────────────────┐
│  Downstream     │
│  (Customer)     │
└─────────────────┘
```

**3. Conformist**

Downstream conforms to upstream model.

**4. Anti-Corruption Layer**

Downstream protects itself with translation layer.

### Example: E-Commerce Context Map

```
┌──────────────────┐
│  Sales Context   │
│  (Upstream)      │
└────────┬─────────┘
         │ OrderPlaced Event
         ▼
┌──────────────────┐     ┌──────────────────┐
│ Fulfillment      │────►│  Shipping        │
│ Context          │     │  Context         │
│ (ACL)            │     │  (External)      │
└──────────────────┘     └──────────────────┘
```

## Ubiquitous Language

### Building Ubiquitous Language

**1. Collaborate with Domain Experts**

Hold workshops to identify key terms:

```
Sales Team: "When a customer places an order..."
Developer: "So we create an Order entity?"
Sales Team: "Yes, but it's not confirmed until payment is processed"
Developer: "So we have OrderPlaced and OrderConfirmed events?"
Sales Team: "Exactly!"
```

**2. Document the Language**

Create a glossary:

```markdown
# Sales Context - Ubiquitous Language

**Order**: A customer's request to purchase products
- States: Pending, Confirmed, Shipped, Delivered, Cancelled
- An order is "placed" when created
- An order is "confirmed" after payment

**Customer**: A person who purchases products
- Has purchase history
- Earns loyalty points

**Product**: An item available for purchase
- Has price and inventory

**Place Order**: Action of creating a new order
**Confirm Order**: Action of finalizing order after payment
**Cancel Order**: Action of voiding an order
```

**3. Use the Language in Code**

```kotlin
// ✅ Uses ubiquitous language
class Order {
    fun confirm() { ... }
    fun cancel(reason: String) { ... }
}

class PlaceOrderUseCase { ... }
class ConfirmOrderUseCase { ... }

// ❌ Doesn't use ubiquitous language
class Order {
    fun finalize() { ... }
    fun abort() { ... }
}

class CreateOrderService { ... }
```

**4. Refine Continuously**

As understanding deepens, update the language:

```
Initial: "Process Order"
Refined: "Confirm Order" (more specific)

Initial: "Order Status"
Refined: "Order Lifecycle State" (clearer intent)
```

## Summary

DDD tactical patterns provide:

- **Aggregates**: Consistency boundaries for domain logic
- **Repositories**: Collection-like access to aggregates
- **Domain Events**: Communication between aggregates
- **Anti-Corruption Layers**: Protection from external systems
- **Ubiquitous Language**: Shared understanding between developers and domain experts

Key takeaways:

1. Identify bounded contexts through event storming and language analysis
2. Model aggregates as consistency boundaries
3. Keep aggregates small and reference others by ID
4. Use repositories for aggregate persistence
5. Publish domain events for cross-aggregate communication
6. Protect your domain with anti-corruption layers
7. Maintain ubiquitous language in code and conversations

