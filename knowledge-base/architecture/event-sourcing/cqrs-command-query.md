# CQRS: Command Query Responsibility Segregation

## Overview

CQRS (Command Query Responsibility Segregation) is a pattern that separates read and write operations into independent models. Commands modify state, while queries read state. Each can be optimized independently.

## Core Concepts

### Commands

Commands represent requests to change state. They:

- Are imperative (e.g., `PlaceOrder`, `ConfirmPayment`)
- Modify state
- Return success/failure
- Are processed synchronously or asynchronously
- Validate business rules

```kotlin
// Command
data class PlaceOrderCommand(
    val customerId: String,
    val items: List<OrderItem>,
    val shippingAddress: Address
)

// Command Handler
class PlaceOrderCommandHandler(
    private val orderRepository: OrderRepository,
    private val eventPublisher: EventPublisher
) {
    suspend fun handle(command: PlaceOrderCommand): Result<String> {
        return try {
            // Create aggregate
            val order = Order.create(
                customerId = command.customerId,
                items = command.items,
                shippingAddress = command.shippingAddress
            )
            
            // Validate business rules
            if (order.totalAmount > 10000) {
                return Result.failure(Exception("Order exceeds maximum amount"))
            }
            
            // Save aggregate
            orderRepository.save(order)
            
            // Publish events
            order.getUncommittedEvents().forEach { eventPublisher.publish(it) }
            
            Result.success(order.id)
        } catch (e: Exception) {
            Result.failure(e)
        }
    }
}
```

### Queries

Queries read state without modifying it. They:

- Are declarative (e.g., `GetOrderById`, `ListCustomerOrders`)
- Don't modify state
- Return data
- Are optimized for read performance
- Can be cached

```kotlin
// Query
data class GetOrderByIdQuery(val orderId: String)

// Query Handler
class GetOrderByIdQueryHandler(private val orderQueryService: OrderQueryService) {
    suspend fun handle(query: GetOrderByIdQuery): OrderSummary? {
        return orderQueryService.getOrderSummary(query.orderId)
    }
}

// Query Service (uses read model)
class OrderQueryService(private val database: Database) {
    suspend fun getOrderSummary(orderId: String): OrderSummary? {
        return database.query("""
            SELECT order_id, customer_id, total_amount, status 
            FROM order_summaries 
            WHERE order_id = ?
        """) { rs ->
            if (rs.next()) {
                OrderSummary(
                    orderId = rs.getString(1),
                    customerId = rs.getString(2),
                    totalAmount = rs.getBigDecimal(3),
                    status = rs.getString(4)
                )
            } else null
        }
    }
}
```

## CQRS Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    Application Layer                         │
├─────────────────────────────────────────────────────────────┤
│                                                               │
│  Commands                          Queries                   │
│     ↓                                 ↓                       │
│  Command Handlers              Query Handlers                │
│     ↓                                 ↓                       │
│  Write Model (Event Store)     Read Models (Projections)    │
│     ↓                                 ↓                       │
│  Events                         Optimized Data               │
│     ↓                                 ↓                       │
│  Projections ──────────────────→ Read Model Updates         │
│                                                               │
└─────────────────────────────────────────────────────────────┘
```

## Command Bus Pattern

```kotlin
interface CommandHandler<C : Command, R> {
    suspend fun handle(command: C): Result<R>
}

interface CommandBus {
    suspend fun <C : Command, R> execute(command: C): Result<R>
}

class SimpleCommandBus(
    private val handlers: Map<KClass<*>, CommandHandler<*, *>>
) : CommandBus {
    override suspend fun <C : Command, R> execute(command: C): Result<R> {
        @Suppress("UNCHECKED_CAST")
        val handler = handlers[command::class] as? CommandHandler<C, R>
            ?: return Result.failure(Exception("No handler for ${command::class.simpleName}"))
        
        return handler.handle(command)
    }
}

// Usage
val commandBus = SimpleCommandBus(mapOf(
    PlaceOrderCommand::class to PlaceOrderCommandHandler(orderRepository, eventPublisher),
    ConfirmPaymentCommand::class to ConfirmPaymentCommandHandler(paymentService, eventPublisher)
))

val result = commandBus.execute(PlaceOrderCommand(...))
```

## Query Bus Pattern

```kotlin
interface QueryHandler<Q : Query, R> {
    suspend fun handle(query: Q): R?
}

interface QueryBus {
    suspend fun <Q : Query, R> execute(query: Q): R?
}

class SimpleQueryBus(
    private val handlers: Map<KClass<*>, QueryHandler<*, *>>
) : QueryBus {
    override suspend fun <Q : Query, R> execute(query: Q): R? {
        @Suppress("UNCHECKED_CAST")
        val handler = handlers[query::class] as? QueryHandler<Q, R>
            ?: return null
        
        return handler.handle(query)
    }
}

// Usage
val queryBus = SimpleQueryBus(mapOf(
    GetOrderByIdQuery::class to GetOrderByIdQueryHandler(orderQueryService),
    ListCustomerOrdersQuery::class to ListCustomerOrdersQueryHandler(orderQueryService)
))

val order = queryBus.execute(GetOrderByIdQuery("order-123"))
```

## Write Model

The write model handles commands and generates events:

```kotlin
class Order {
    var id: String = ""
    var customerId: String = ""
    var items: MutableList<OrderItem> = mutableListOf()
    var status: OrderStatus = OrderStatus.PENDING
    var totalAmount: BigDecimal = BigDecimal.ZERO
    
    private val uncommittedEvents = mutableListOf<DomainEvent>()
    
    fun placeOrder(customerId: String, items: List<OrderItem>) {
        val totalAmount = items.sumOf { it.price }
        
        // Validate business rules
        if (totalAmount <= BigDecimal.ZERO) {
            throw IllegalArgumentException("Order must have items")
        }
        
        // Generate event
        val event = OrderPlaced(
            aggregateId = UUID.randomUUID().toString(),
            eventId = UUID.randomUUID().toString(),
            timestamp = Instant.now(),
            customerId = customerId,
            items = items,
            totalAmount = totalAmount
        )
        
        applyEvent(event)
        uncommittedEvents.add(event)
    }
    
    fun confirmOrder() {
        if (status != OrderStatus.PLACED) {
            throw IllegalStateException("Order must be in PLACED status")
        }
        
        val event = OrderConfirmed(
            aggregateId = id,
            eventId = UUID.randomUUID().toString(),
            timestamp = Instant.now()
        )
        
        applyEvent(event)
        uncommittedEvents.add(event)
    }
    
    private fun applyEvent(event: DomainEvent) {
        when (event) {
            is OrderPlaced -> {
                this.id = event.aggregateId
                this.customerId = event.customerId
                this.items = event.items.toMutableList()
                this.totalAmount = event.totalAmount
                this.status = OrderStatus.PLACED
            }
            is OrderConfirmed -> {
                this.status = OrderStatus.CONFIRMED
            }
        }
    }
    
    fun getUncommittedEvents(): List<DomainEvent> = uncommittedEvents.toList()
    
    fun clearUncommittedEvents() = uncommittedEvents.clear()
}
```

## Read Models

Read models are optimized for queries:

```kotlin
// Read Model 1: Order Summary
data class OrderSummary(
    val orderId: String,
    val customerId: String,
    val totalAmount: BigDecimal,
    val status: String,
    val createdAt: Instant
)

// Read Model 2: Customer Orders
data class CustomerOrdersView(
    val customerId: String,
    val orderCount: Int,
    val totalSpent: BigDecimal,
    val recentOrders: List<OrderSummary>
)

// Read Model 3: Revenue Report
data class RevenueReport(
    val month: YearMonth,
    val totalRevenue: BigDecimal,
    val orderCount: Int,
    val averageOrderValue: BigDecimal
)
```

## Synchronization Between Models

### Event-Driven Synchronization

```kotlin
class OrderEventHandler(
    private val orderSummaryProjection: OrderSummaryProjection,
    private val customerOrdersProjection: CustomerOrdersProjection,
    private val revenueProjection: RevenueProjection
) {
    suspend fun handle(event: DomainEvent) {
        when (event) {
            is OrderPlaced -> {
                orderSummaryProjection.handle(event)
                customerOrdersProjection.handle(event)
                revenueProjection.handle(event)
            }
            is OrderConfirmed -> {
                orderSummaryProjection.handle(event)
                customerOrdersProjection.handle(event)
            }
        }
    }
}
```

### Asynchronous Synchronization

```kotlin
class AsyncProjectionService(
    private val eventStore: EventStore,
    private val projectionHandlers: Map<String, ProjectionHandler>,
    private val kafkaProducer: KafkaProducer
) {
    suspend fun publishEvents() {
        val events = eventStore.getAllEventsSince(lastProcessedSequence)
        
        events.forEach { event ->
            kafkaProducer.send("events", event)
        }
    }
}

class ProjectionConsumer(
    private val projectionHandlers: Map<String, ProjectionHandler>
) {
    suspend fun consumeEvents(topic: String) {
        kafkaConsumer.subscribe(listOf(topic))
        
        while (true) {
            val records = kafkaConsumer.poll(Duration.ofSeconds(1))
            
            records.forEach { record ->
                val event = Json.decodeFromString<DomainEvent>(record.value())
                projectionHandlers.values.forEach { it.handle(event) }
            }
        }
    }
}
```

## Benefits of CQRS

### 1. Independent Scaling

```
Write Model (Event Store)  ← Few writes, optimized for throughput
                           
Read Models (Projections)  ← Many reads, optimized for queries
```

### 2. Optimized Data Structures

```kotlin
// Write Model: Normalized
data class Order(
    val id: String,
    val customerId: String,
    val items: List<OrderItem>
)

// Read Model 1: Denormalized for summary
data class OrderSummary(
    val orderId: String,
    val customerName: String,
    val customerEmail: String,
    val itemCount: Int,
    val totalAmount: BigDecimal
)

// Read Model 2: Denormalized for reporting
data class OrderReport(
    val orderId: String,
    val customerSegment: String,
    val productCategories: List<String>,
    val revenue: BigDecimal,
    val profitMargin: BigDecimal
)
```

### 3. Simplified Business Logic

Commands focus on business rules, queries focus on data retrieval:

```kotlin
// Command: Complex business logic
class PlaceOrderCommandHandler {
    suspend fun handle(command: PlaceOrderCommand): Result<String> {
        // Validate inventory
        // Check customer credit
        // Apply discounts
        // Calculate taxes
        // Generate events
    }
}

// Query: Simple data retrieval
class GetOrderByIdQueryHandler {
    suspend fun handle(query: GetOrderByIdQuery): OrderSummary? {
        // Simple SELECT from read model
    }
}
```

### 4. Event-Driven Architecture

CQRS naturally fits with event-driven systems:

```
Commands → Events → Projections → Queries
```

## Challenges of CQRS

### 1. Eventual Consistency

Read models are eventually consistent with the write model:

```kotlin
// Write happens immediately
commandBus.execute(PlaceOrderCommand(...))

// Read model updates asynchronously
// There's a delay before the order appears in queries
```

### 2. Increased Complexity

CQRS adds complexity compared to simple CRUD:

```
Simple CRUD:  Request → Database → Response

CQRS:         Command → Write Model → Events → Projections → Query → Response
```

### 3. Multiple Data Stores

Managing multiple read models requires careful synchronization:

```
Write Model (PostgreSQL)
    ↓
Events
    ↓
Read Model 1 (PostgreSQL)
Read Model 2 (Elasticsearch)
Read Model 3 (Redis)
```

## CQRS with Event Sourcing

CQRS and event sourcing work well together:

```kotlin
// Write Model: Event Sourcing
class OrderRepository(private val eventStore: EventStore) {
    suspend fun save(order: Order) {
        eventStore.append(order.id, order.getUncommittedEvents())
        order.clearUncommittedEvents()
    }
    
    suspend fun getById(orderId: String): Order {
        val events = eventStore.getEvents(orderId)
        return Order.fromEvents(events)
    }
}

// Read Models: Projections
class OrderSummaryProjection(private val database: Database) {
    suspend fun handle(event: OrderPlaced) {
        database.execute("""
            INSERT INTO order_summaries (order_id, customer_id, total_amount, status)
            VALUES (?, ?, ?, ?)
        """) { stmt ->
            stmt.setString(1, event.aggregateId)
            stmt.setString(2, event.customerId)
            stmt.setBigDecimal(3, event.totalAmount)
            stmt.setString(4, "PLACED")
        }
    }
}
```

## REST API with CQRS

```kotlin
@RestController
@RequestMapping("/api/orders")
class OrderController(
    private val commandBus: CommandBus,
    private val queryBus: QueryBus
) {
    @PostMapping
    suspend fun placeOrder(@RequestBody request: PlaceOrderRequest): ResponseEntity<String> {
        val command = PlaceOrderCommand(
            customerId = request.customerId,
            items = request.items,
            shippingAddress = request.shippingAddress
        )
        
        return when (val result = commandBus.execute(command)) {
            is Result.Success -> ResponseEntity.ok(result.value)
            is Result.Failure -> ResponseEntity.badRequest().build()
        }
    }
    
    @GetMapping("/{orderId}")
    suspend fun getOrder(@PathVariable orderId: String): ResponseEntity<OrderSummary> {
        val query = GetOrderByIdQuery(orderId)
        val order = queryBus.execute(query)
        
        return if (order != null) {
            ResponseEntity.ok(order)
        } else {
            ResponseEntity.notFound().build()
        }
    }
    
    @GetMapping("/customer/{customerId}")
    suspend fun getCustomerOrders(@PathVariable customerId: String): ResponseEntity<List<OrderSummary>> {
        val query = ListCustomerOrdersQuery(customerId)
        val orders = queryBus.execute(query) ?: emptyList()
        return ResponseEntity.ok(orders)
    }
}
```

## When to Use CQRS

Use CQRS when:

- Read and write patterns are significantly different
- You need independent scaling of reads and writes
- You have complex reporting requirements
- You're using event sourcing
- You have multiple read models for different use cases

## When NOT to Use CQRS

Avoid CQRS for:

- Simple CRUD applications
- Consistent read/write patterns
- Small teams (adds complexity)
- Real-time consistency requirements
- Simple reporting needs

## Next Steps

- Learn about [Eventual Consistency](eventual-consistency.md)
- Explore [Event Versioning](event-versioning-upcasting.md)
- Study [Saga Patterns](saga-patterns.md) for distributed transactions
