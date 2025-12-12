# Hexagonal Architecture Implementation Guide

## Overview

This guide provides step-by-step instructions for implementing hexagonal architecture (also known as ports and adapters) in real-world applications. It covers practical implementation patterns, dependency injection strategies, testing approaches, and common pitfalls across multiple technologies.

## Table of Contents

1. [Core Concepts Review](#core-concepts-review)
2. [Step-by-Step Implementation](#step-by-step-implementation)
3. [Dependency Injection Patterns](#dependency-injection-patterns)
4. [Testing Strategies](#testing-strategies)
5. [Common Mistakes and Solutions](#common-mistakes-and-solutions)
6. [Migration from Layered Architecture](#migration-from-layered-architecture)
7. [Real-World Examples](#real-world-examples)

## Core Concepts Review

### The Hexagon

The hexagon represents your application's core business logic, isolated from external concerns:

```
        ┌─────────────────────────────────────┐
        │                                     │
        │         Domain Layer                │
        │    (Entities, Value Objects,        │
        │     Domain Services, Events)        │
        │                                     │
        └──────────────┬──────────────────────┘
                       │
        ┌──────────────▼──────────────────────┐
        │                                     │
        │      Application Layer              │
        │   (Use Cases, Commands, Queries)    │
        │                                     │
        └──────────────┬──────────────────────┘
                       │
         ┌─────────────┴─────────────┐
         │                           │
    ┌────▼────┐                 ┌────▼────┐
    │ Primary │                 │Secondary│
    │ Adapters│                 │ Adapters│
    │(HTTP,CLI│                 │(DB, API)│
    └─────────┘                 └─────────┘
```

### Key Principles

1. **Dependency Rule**: Dependencies point inward. Domain knows nothing about outer layers.
2. **Ports**: Interfaces defined by the application (what it needs)
3. **Adapters**: Implementations of ports (how it's done)
4. **Primary Adapters**: Drive the application (HTTP controllers, CLI)
5. **Secondary Adapters**: Driven by the application (databases, external APIs)

## Step-by-Step Implementation

### Step 1: Define Your Domain Model

Start with pure business logic, no infrastructure concerns.

**Kotlin Example:**

```kotlin
// domain/entities/Order.kt
package com.example.domain.entities

import com.example.domain.valueobjects.*
import com.example.domain.events.OrderPlacedEvent
import java.time.Instant

class Order private constructor(
    val id: OrderId,
    val customerId: CustomerId,
    private val items: MutableList<OrderItem>,
    var status: OrderStatus,
    val createdAt: Instant
) {
    private val domainEvents = mutableListOf<DomainEvent>()
    
    companion object {
        fun create(customerId: CustomerId, items: List<OrderItem>): Order {
            require(items.isNotEmpty()) { "Order must have at least one item" }
            
            val order = Order(
                id = OrderId.generate(),
                customerId = customerId,
                items = items.toMutableList(),
                status = OrderStatus.PENDING,
                createdAt = Instant.now()
            )
            
            order.domainEvents.add(OrderPlacedEvent(order.id, customerId, Instant.now()))
            return order
        }
    }
    
    fun addItem(item: OrderItem) {
        require(status == OrderStatus.PENDING) { "Cannot modify confirmed order" }
        items.add(item)
    }
    
    fun confirm() {
        require(status == OrderStatus.PENDING) { "Order already confirmed" }
        status = OrderStatus.CONFIRMED
    }
    
    fun totalAmount(): Money {
        return items.fold(Money.zero()) { acc, item -> acc + item.totalPrice() }
    }
    
    fun getItems(): List<OrderItem> = items.toList()
    fun getDomainEvents(): List<DomainEvent> = domainEvents.toList()
    fun clearDomainEvents() = domainEvents.clear()
}
```

**TypeScript Example:**

```typescript
// domain/entities/Order.ts
import { OrderId, CustomerId, Money, OrderStatus } from '../value-objects';
import { OrderItem } from './OrderItem';
import { OrderPlacedEvent } from '../events';

export class Order {
    private domainEvents: DomainEvent[] = [];
    
    private constructor(
        public readonly id: OrderId,
        public readonly customerId: CustomerId,
        private items: OrderItem[],
        public status: OrderStatus,
        public readonly createdAt: Date
    ) {}
    
    static create(customerId: CustomerId, items: OrderItem[]): Order {
        if (items.length === 0) {
            throw new Error('Order must have at least one item');
        }
        
        const order = new Order(
            OrderId.generate(),
            customerId,
            [...items],
            OrderStatus.PENDING,
            new Date()
        );
        
        order.domainEvents.push(new OrderPlacedEvent(order.id, customerId, new Date()));
        return order;
    }
    
    addItem(item: OrderItem): void {
        if (this.status !== OrderStatus.PENDING) {
            throw new Error('Cannot modify confirmed order');
        }
        this.items.push(item);
    }
    
    confirm(): void {
        if (this.status !== OrderStatus.PENDING) {
            throw new Error('Order already confirmed');
        }
        this.status = OrderStatus.CONFIRMED;
    }
    
    totalAmount(): Money {
        return this.items.reduce(
            (acc, item) => acc.add(item.totalPrice()),
            Money.zero()
        );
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
}
```

### Step 2: Define Repository Ports (Interfaces)

Ports are defined in the domain layer, representing what the domain needs.

**Kotlin Example:**

```kotlin
// domain/repositories/OrderRepository.kt
package com.example.domain.repositories

import com.example.domain.entities.Order
import com.example.domain.valueobjects.OrderId
import com.example.domain.valueobjects.CustomerId

interface OrderRepository {
    suspend fun save(order: Order): Order
    suspend fun findById(id: OrderId): Order?
    suspend fun findByCustomerId(customerId: CustomerId): List<Order>
    suspend fun delete(id: OrderId)
}
```

**Python Example:**

```python
# domain/repositories/order_repository.py
from abc import ABC, abstractmethod
from typing import Optional, List
from domain.entities.order import Order
from domain.value_objects.order_id import OrderId
from domain.value_objects.customer_id import CustomerId

class OrderRepository(ABC):
    @abstractmethod
    async def save(self, order: Order) -> Order:
        """Save an order and return the saved instance."""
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
```

### Step 3: Implement Use Cases (Application Layer)

Use cases orchestrate domain logic and coordinate with repositories.

**Kotlin Example:**

```kotlin
// application/usecases/PlaceOrderUseCase.kt
package com.example.application.usecases

import com.example.domain.entities.Order
import com.example.domain.repositories.OrderRepository
import com.example.domain.valueobjects.CustomerId
import com.example.application.dto.PlaceOrderRequest
import com.example.application.dto.OrderResponse
import com.example.application.ports.EventPublisher

class PlaceOrderUseCase(
    private val orderRepository: OrderRepository,
    private val eventPublisher: EventPublisher
) {
    suspend fun execute(request: PlaceOrderRequest): OrderResponse {
        // 1. Create domain entity
        val order = Order.create(
            customerId = CustomerId(request.customerId),
            items = request.items.map { it.toDomainModel() }
        )
        
        // 2. Persist
        val savedOrder = orderRepository.save(order)
        
        // 3. Publish domain events
        savedOrder.getDomainEvents().forEach { event ->
            eventPublisher.publish(event)
        }
        savedOrder.clearDomainEvents()
        
        // 4. Return DTO
        return OrderResponse.fromDomain(savedOrder)
    }
}
```

**TypeScript Example:**

```typescript
// application/use-cases/PlaceOrderUseCase.ts
import { Order } from '../../domain/entities/Order';
import { OrderRepository } from '../../domain/repositories/OrderRepository';
import { CustomerId } from '../../domain/value-objects';
import { PlaceOrderRequest, OrderResponse } from '../dto';
import { EventPublisher } from '../ports/EventPublisher';

export class PlaceOrderUseCase {
    constructor(
        private readonly orderRepository: OrderRepository,
        private readonly eventPublisher: EventPublisher
    ) {}
    
    async execute(request: PlaceOrderRequest): Promise<OrderResponse> {
        // 1. Create domain entity
        const order = Order.create(
            new CustomerId(request.customerId),
            request.items.map(item => item.toDomainModel())
        );
        
        // 2. Persist
        const savedOrder = await this.orderRepository.save(order);
        
        // 3. Publish domain events
        for (const event of savedOrder.getDomainEvents()) {
            await this.eventPublisher.publish(event);
        }
        savedOrder.clearDomainEvents();
        
        // 4. Return DTO
        return OrderResponse.fromDomain(savedOrder);
    }
}
```

### Step 4: Implement Secondary Adapters (Infrastructure)

Adapters implement the ports defined by the domain.

**Kotlin with Spring Data JPA:**

```kotlin
// infrastructure/persistence/JpaOrderRepository.kt
package com.example.infrastructure.persistence

import com.example.domain.entities.Order
import com.example.domain.repositories.OrderRepository
import com.example.domain.valueobjects.OrderId
import com.example.domain.valueobjects.CustomerId
import com.example.infrastructure.persistence.jpa.OrderJpaRepository
import com.example.infrastructure.persistence.mappers.OrderMapper
import org.springframework.stereotype.Repository

@Repository
class JpaOrderRepositoryAdapter(
    private val jpaRepository: OrderJpaRepository,
    private val mapper: OrderMapper
) : OrderRepository {
    
    override suspend fun save(order: Order): Order {
        val entity = mapper.toEntity(order)
        val saved = jpaRepository.save(entity)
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
}
```

**TypeScript with TypeORM:**

```typescript
// infrastructure/persistence/TypeOrmOrderRepository.ts
import { Repository } from 'typeorm';
import { OrderRepository } from '../../domain/repositories/OrderRepository';
import { Order } from '../../domain/entities/Order';
import { OrderId, CustomerId } from '../../domain/value-objects';
import { OrderEntity } from './entities/OrderEntity';
import { OrderMapper } from './mappers/OrderMapper';

export class TypeOrmOrderRepository implements OrderRepository {
    constructor(
        private readonly repository: Repository<OrderEntity>,
        private readonly mapper: OrderMapper
    ) {}
    
    async save(order: Order): Promise<Order> {
        const entity = this.mapper.toEntity(order);
        const saved = await this.repository.save(entity);
        return this.mapper.toDomain(saved);
    }
    
    async findById(id: OrderId): Promise<Order | null> {
        const entity = await this.repository.findOne({
            where: { id: id.value },
            relations: ['items']
        });
        
        return entity ? this.mapper.toDomain(entity) : null;
    }
    
    async findByCustomerId(customerId: CustomerId): Promise<Order[]> {
        const entities = await this.repository.find({
            where: { customerId: customerId.value },
            relations: ['items']
        });
        
        return entities.map(entity => this.mapper.toDomain(entity));
    }
    
    async delete(id: OrderId): Promise<void> {
        await this.repository.delete({ id: id.value });
    }
}
```

### Step 5: Implement Primary Adapters (Controllers)

Controllers translate HTTP requests to use case calls.

**Kotlin with Spring Boot:**

```kotlin
// interfaces/http/OrderController.kt
package com.example.interfaces.http

import com.example.application.usecases.PlaceOrderUseCase
import com.example.application.dto.PlaceOrderRequest
import com.example.application.dto.OrderResponse
import org.springframework.http.HttpStatus
import org.springframework.web.bind.annotation.*

@RestController
@RequestMapping("/api/orders")
class OrderController(
    private val placeOrderUseCase: PlaceOrderUseCase
) {
    
    @PostMapping
    @ResponseStatus(HttpStatus.CREATED)
    suspend fun placeOrder(@RequestBody request: PlaceOrderRequest): OrderResponse {
        return placeOrderUseCase.execute(request)
    }
}
```

**TypeScript with NestJS:**

```typescript
// interfaces/http/OrderController.ts
import { Controller, Post, Body, HttpCode, HttpStatus } from '@nestjs/common';
import { PlaceOrderUseCase } from '../../application/use-cases/PlaceOrderUseCase';
import { PlaceOrderRequest, OrderResponse } from '../../application/dto';

@Controller('api/orders')
export class OrderController {
    constructor(private readonly placeOrderUseCase: PlaceOrderUseCase) {}
    
    @Post()
    @HttpCode(HttpStatus.CREATED)
    async placeOrder(@Body() request: PlaceOrderRequest): Promise<OrderResponse> {
        return await this.placeOrderUseCase.execute(request);
    }
}
```

## Dependency Injection Patterns

### Spring Boot (Kotlin/Java)

```kotlin
// infrastructure/config/ApplicationConfig.kt
package com.example.infrastructure.config

import com.example.application.usecases.PlaceOrderUseCase
import com.example.application.ports.EventPublisher
import com.example.domain.repositories.OrderRepository
import com.example.infrastructure.persistence.JpaOrderRepositoryAdapter
import com.example.infrastructure.messaging.KafkaEventPublisher
import org.springframework.context.annotation.Bean
import org.springframework.context.annotation.Configuration

@Configuration
class ApplicationConfig {
    
    @Bean
    fun placeOrderUseCase(
        orderRepository: OrderRepository,
        eventPublisher: EventPublisher
    ): PlaceOrderUseCase {
        return PlaceOrderUseCase(orderRepository, eventPublisher)
    }
    
    // Adapters are auto-discovered via @Repository and @Component annotations
}
```

### NestJS (TypeScript)

```typescript
// infrastructure/config/AppModule.ts
import { Module } from '@nestjs/common';
import { TypeOrmModule } from '@nestjs/typeorm';
import { OrderController } from '../../interfaces/http/OrderController';
import { PlaceOrderUseCase } from '../../application/use-cases/PlaceOrderUseCase';
import { TypeOrmOrderRepository } from '../persistence/TypeOrmOrderRepository';
import { OrderEntity } from '../persistence/entities/OrderEntity';
import { OrderMapper } from '../persistence/mappers/OrderMapper';
import { KafkaEventPublisher } from '../messaging/KafkaEventPublisher';

@Module({
    imports: [TypeOrmModule.forFeature([OrderEntity])],
    controllers: [OrderController],
    providers: [
        PlaceOrderUseCase,
        {
            provide: 'OrderRepository',
            useClass: TypeOrmOrderRepository
        },
        {
            provide: 'EventPublisher',
            useClass: KafkaEventPublisher
        },
        OrderMapper
    ]
})
export class AppModule {}
```

### FastAPI (Python)

```python
# infrastructure/dependencies.py
from functools import lru_cache
from sqlalchemy.ext.asyncio import AsyncSession
from application.use_cases.place_order_use_case import PlaceOrderUseCase
from infrastructure.persistence.sqlalchemy_order_repository import SqlAlchemyOrderRepository
from infrastructure.messaging.kafka_event_publisher import KafkaEventPublisher

@lru_cache()
def get_event_publisher() -> EventPublisher:
    return KafkaEventPublisher()

def get_order_repository(session: AsyncSession) -> OrderRepository:
    return SqlAlchemyOrderRepository(session)

def get_place_order_use_case(
    repository: OrderRepository = Depends(get_order_repository),
    publisher: EventPublisher = Depends(get_event_publisher)
) -> PlaceOrderUseCase:
    return PlaceOrderUseCase(repository, publisher)
```

### Rust (Manual DI)

```rust
// infrastructure/config/app_state.rs
use std::sync::Arc;
use crate::application::use_cases::PlaceOrderUseCase;
use crate::infrastructure::persistence::SqlxOrderRepository;
use crate::infrastructure::messaging::KafkaEventPublisher;

pub struct AppState {
    pub place_order_use_case: Arc<PlaceOrderUseCase>,
}

impl AppState {
    pub fn new(db_pool: sqlx::PgPool) -> Self {
        let order_repository = Arc::new(SqlxOrderRepository::new(db_pool.clone()));
        let event_publisher = Arc::new(KafkaEventPublisher::new());
        
        let place_order_use_case = Arc::new(PlaceOrderUseCase::new(
            order_repository,
            event_publisher
        ));
        
        Self {
            place_order_use_case
        }
    }
}
```

## Testing Strategies

### Testing Domain Layer

Domain tests should be pure unit tests with no dependencies.

```kotlin
// domain/entities/OrderTest.kt
class OrderTest {
    
    @Test
    fun `should create order with items`() {
        val customerId = CustomerId("customer-123")
        val items = listOf(
            OrderItem.create(ProductId("prod-1"), Quantity(2), Money(10.0))
        )
        
        val order = Order.create(customerId, items)
        
        assertEquals(OrderStatus.PENDING, order.status)
        assertEquals(1, order.getItems().size)
        assertEquals(Money(20.0), order.totalAmount())
    }
    
    @Test
    fun `should not allow adding items to confirmed order`() {
        val order = Order.create(
            CustomerId("customer-123"),
            listOf(OrderItem.create(ProductId("prod-1"), Quantity(1), Money(10.0)))
        )
        order.confirm()
        
        assertThrows<IllegalArgumentException> {
            order.addItem(OrderItem.create(ProductId("prod-2"), Quantity(1), Money(5.0)))
        }
    }
}
```

### Testing Application Layer

Use test doubles for repositories and external services.

```kotlin
// application/usecases/PlaceOrderUseCaseTest.kt
class PlaceOrderUseCaseTest {
    
    private lateinit var orderRepository: OrderRepository
    private lateinit var eventPublisher: EventPublisher
    private lateinit var useCase: PlaceOrderUseCase
    
    @BeforeEach
    fun setup() {
        orderRepository = mockk()
        eventPublisher = mockk()
        useCase = PlaceOrderUseCase(orderRepository, eventPublisher)
    }
    
    @Test
    fun `should place order and publish event`() = runBlocking {
        val request = PlaceOrderRequest(
            customerId = "customer-123",
            items = listOf(OrderItemRequest("prod-1", 2, 10.0))
        )
        
        coEvery { orderRepository.save(any()) } answers { firstArg() }
        coEvery { eventPublisher.publish(any()) } just Runs
        
        val response = useCase.execute(request)
        
        assertNotNull(response.orderId)
        assertEquals("customer-123", response.customerId)
        coVerify { orderRepository.save(any()) }
        coVerify { eventPublisher.publish(any()) }
    }
}
```

### Testing Infrastructure Layer

Use test containers or in-memory databases.

```kotlin
// infrastructure/persistence/JpaOrderRepositoryTest.kt
@DataJpaTest
@AutoConfigureTestDatabase(replace = AutoConfigureTestDatabase.Replace.NONE)
@Testcontainers
class JpaOrderRepositoryTest {
    
    @Container
    val postgres = PostgreSQLContainer<Nothing>("postgres:15-alpine")
    
    @Autowired
    lateinit var jpaRepository: OrderJpaRepository
    
    @Autowired
    lateinit var mapper: OrderMapper
    
    private lateinit var repository: OrderRepository
    
    @BeforeEach
    fun setup() {
        repository = JpaOrderRepositoryAdapter(jpaRepository, mapper)
    }
    
    @Test
    fun `should save and retrieve order`() = runBlocking {
        val order = Order.create(
            CustomerId("customer-123"),
            listOf(OrderItem.create(ProductId("prod-1"), Quantity(1), Money(10.0)))
        )
        
        val saved = repository.save(order)
        val retrieved = repository.findById(saved.id)
        
        assertNotNull(retrieved)
        assertEquals(saved.id, retrieved?.id)
        assertEquals(saved.customerId, retrieved?.customerId)
    }
}
```

### Testing Controllers (Integration Tests)

Test the full HTTP flow.

```kotlin
// interfaces/http/OrderControllerTest.kt
@SpringBootTest(webEnvironment = SpringBootTest.WebEnvironment.RANDOM_PORT)
class OrderControllerTest {
    
    @Autowired
    lateinit var restTemplate: TestRestTemplate
    
    @Test
    fun `should place order via HTTP`() {
        val request = PlaceOrderRequest(
            customerId = "customer-123",
            items = listOf(OrderItemRequest("prod-1", 2, 10.0))
        )
        
        val response = restTemplate.postForEntity(
            "/api/orders",
            request,
            OrderResponse::class.java
        )
        
        assertEquals(HttpStatus.CREATED, response.statusCode)
        assertNotNull(response.body?.orderId)
    }
}
```

## Common Mistakes and Solutions

### Mistake 1: Domain Logic in Controllers

**Wrong:**

```kotlin
@PostMapping
fun placeOrder(@RequestBody request: PlaceOrderRequest): OrderResponse {
    // ❌ Business logic in controller
    if (request.items.isEmpty()) {
        throw BadRequestException("Order must have items")
    }
    
    val order = Order(...)
    orderRepository.save(order)
    return OrderResponse.fromDomain(order)
}
```

**Correct:**

```kotlin
@PostMapping
fun placeOrder(@RequestBody request: PlaceOrderRequest): OrderResponse {
    // ✅ Delegate to use case
    return placeOrderUseCase.execute(request)
}
```

### Mistake 2: Infrastructure Dependencies in Domain

**Wrong:**

```kotlin
// ❌ Domain entity depends on JPA
@Entity
@Table(name = "orders")
class Order(
    @Id
    @GeneratedValue
    val id: Long,
    ...
)
```

**Correct:**

```kotlin
// ✅ Pure domain entity
class Order(
    val id: OrderId,
    ...
)

// Separate persistence entity
@Entity
@Table(name = "orders")
class OrderEntity(
    @Id
    val id: String,
    ...
)
```

### Mistake 3: Anemic Domain Model

**Wrong:**

```kotlin
// ❌ No behavior, just data
class Order(
    val id: OrderId,
    val items: List<OrderItem>,
    var status: OrderStatus
)

// Business logic in service
class OrderService {
    fun confirmOrder(order: Order) {
        if (order.status != OrderStatus.PENDING) {
            throw IllegalStateException()
        }
        order.status = OrderStatus.CONFIRMED
    }
}
```

**Correct:**

```kotlin
// ✅ Rich domain model with behavior
class Order {
    fun confirm() {
        require(status == OrderStatus.PENDING) { "Order already confirmed" }
        status = OrderStatus.CONFIRMED
    }
}
```

### Mistake 4: Use Cases Depending on DTOs

**Wrong:**

```kotlin
// ❌ Use case returns HTTP-specific DTO
class PlaceOrderUseCase {
    fun execute(request: HttpRequest): HttpResponse {
        ...
    }
}
```

**Correct:**

```kotlin
// ✅ Use case uses application-layer DTOs
class PlaceOrderUseCase {
    fun execute(request: PlaceOrderRequest): OrderResponse {
        ...
    }
}
```

### Mistake 5: Not Using Value Objects

**Wrong:**

```kotlin
// ❌ Primitive obsession
class Order(
    val id: String,
    val customerId: String,
    val amount: Double
)
```

**Correct:**

```kotlin
// ✅ Value objects for type safety
class Order(
    val id: OrderId,
    val customerId: CustomerId,
    val amount: Money
)
```

## Migration from Layered Architecture

### Step 1: Identify Current Layers

Map your existing layers to hexagonal architecture:

- **Controllers** → Primary Adapters (Interfaces layer)
- **Services** → Split into Use Cases (Application) and Domain Services (Domain)
- **Repositories** → Keep as ports, implementations become Secondary Adapters
- **Entities** → Move to Domain layer, remove infrastructure annotations

### Step 2: Extract Domain Logic

Move business rules from services to entities:

**Before:**

```kotlin
// Service with business logic
class OrderService {
    fun placeOrder(customerId: String, items: List<Item>): Order {
        if (items.isEmpty()) throw Exception("No items")
        val total = items.sumOf { it.price * it.quantity }
        return orderRepository.save(Order(customerId, items, total))
    }
}
```

**After:**

```kotlin
// Domain entity with business logic
class Order {
    companion object {
        fun create(customerId: CustomerId, items: List<OrderItem>): Order {
            require(items.isNotEmpty()) { "Order must have items" }
            return Order(OrderId.generate(), customerId, items, OrderStatus.PENDING)
        }
    }
    
    fun totalAmount(): Money = items.sumOf { it.totalPrice() }
}

// Use case for orchestration
class PlaceOrderUseCase(private val repository: OrderRepository) {
    suspend fun execute(request: PlaceOrderRequest): OrderResponse {
        val order = Order.create(
            CustomerId(request.customerId),
            request.items.map { it.toDomainModel() }
        )
        val saved = repository.save(order)
        return OrderResponse.fromDomain(saved)
    }
}
```

### Step 3: Define Ports

Create interfaces for external dependencies:

```kotlin
// Before: Direct dependency
class OrderService(private val orderRepository: JpaOrderRepository)

// After: Depend on port
class PlaceOrderUseCase(private val orderRepository: OrderRepository)
```

### Step 4: Create Adapters

Wrap existing infrastructure code in adapters:

```kotlin
// Adapter wrapping existing JPA repository
class JpaOrderRepositoryAdapter(
    private val jpaRepository: OrderJpaRepository,
    private val mapper: OrderMapper
) : OrderRepository {
    override suspend fun save(order: Order): Order {
        val entity = mapper.toEntity(order)
        val saved = jpaRepository.save(entity)
        return mapper.toDomain(saved)
    }
}
```

### Step 5: Refactor Gradually

Migrate one feature at a time:

1. Start with a new feature using hexagonal architecture
2. Refactor existing features one by one
3. Keep both architectures running during transition
4. Use feature flags if needed

## Real-World Examples

### E-Commerce Order System

**Domain Layer:**

- `Order` entity with business rules
- `OrderItem` value object
- `Money`, `Quantity` value objects
- `OrderRepository` port
- `PaymentGateway` port

**Application Layer:**

- `PlaceOrderUseCase`
- `CancelOrderUseCase`
- `ProcessPaymentUseCase`

**Infrastructure Layer:**

- `PostgresOrderRepository` (secondary adapter)
- `StripePaymentGateway` (secondary adapter)
- `EmailNotificationService` (secondary adapter)

**Interfaces Layer:**

- `OrderRestController` (primary adapter)
- `OrderEventListener` (primary adapter for async events)

### Banking Transaction System

**Domain Layer:**

- `Account` entity with balance management
- `Transaction` entity
- `Money` value object with currency
- `AccountRepository` port
- `TransactionRepository` port

**Application Layer:**

- `TransferMoneyUseCase`
- `DepositUseCase`
- `WithdrawUseCase`

**Infrastructure Layer:**

- `JpaAccountRepository`
- `JpaTransactionRepository`
- `AuditLogger`

**Interfaces Layer:**

- `AccountRestController`
- `TransactionRestController`

## Summary

Hexagonal architecture provides:

- **Testability**: Easy to test business logic in isolation
- **Flexibility**: Swap implementations without changing business logic
- **Maintainability**: Clear separation of concerns
- **Independence**: Domain doesn't depend on frameworks or databases

Key takeaways:

1. Start with domain model (entities, value objects)
2. Define ports (interfaces) in domain/application layers
3. Implement use cases for orchestration
4. Create adapters for infrastructure concerns
5. Keep dependencies pointing inward
6. Test each layer independently
7. Migrate gradually from existing architectures
