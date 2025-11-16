# CQRS with Kafka

## Overview

Command Query Responsibility Segregation (CQRS) separates read and write operations into different models. Kafka serves as the event bus that synchronizes the write model (command side) with read models (query side).

## Architecture

```
┌──────────────────────────────────────────────────────────┐
│                    Command Side                          │
│  ┌────────────┐    ┌──────────────┐    ┌─────────────┐ │
│  │  Commands  │───▶│  Aggregates  │───▶│ Event Store │ │
│  └────────────┘    └──────────────┘    └──────┬──────┘ │
└────────────────────────────────────────────────┼────────┘
                                                  │
                                                  ▼
                                            ┌──────────┐
                                            │  Kafka   │
                                            └────┬─────┘
                                                  │
                    ┌─────────────────────────────┼─────────────────────────────┐
                    │                             │                             │
                    ▼                             ▼                             ▼
┌───────────────────────────┐  ┌───────────────────────────┐  ┌───────────────────────────┐
│    Query Side 1           │  │    Query Side 2           │  │    Query Side 3           │
│  ┌─────────────────────┐  │  │  ┌─────────────────────┐  │  │  ┌─────────────────────┐  │
│  │  Event Handlers     │  │  │  │  Event Handlers     │  │  │  │  Event Handlers     │  │
│  └──────────┬──────────┘  │  │  └──────────┬──────────┘  │  │  └──────────┬──────────┘  │
│             ▼              │  │             ▼              │  │             ▼              │
│  ┌─────────────────────┐  │  │  ┌─────────────────────┐  │  │  ┌─────────────────────┐  │
│  │  Read Model (SQL)   │  │  │  │ Read Model (Elastic)│  │  │  │ Read Model (Redis)  │  │
│  └─────────────────────┘  │  │  └─────────────────────┘  │  │  └─────────────────────┘  │
└───────────────────────────┘  └───────────────────────────┘  └───────────────────────────┘
```

## Command Side Implementation

### Commands

```kotlin
sealed interface OrderCommand {
    val tenantId: UUID
}

data class CreateOrderCommand(
    override val tenantId: UUID,
    val customerId: UUID,
    val items: List<OrderItem>,
    val totalAmount: Money
) : OrderCommand

data class CancelOrderCommand(
    override val tenantId: UUID,
    val orderId: UUID,
    val reason: String
) : OrderCommand
```

### Command Handler

```kotlin
@Service
class OrderCommandHandler(
    private val eventStore: OrderEventStore,
    private val eventPublisher: EventPublisher
) {
    
    fun handle(command: CreateOrderCommand): UUID {
        // 1. Create aggregate
        val order = Order.create(
            orderId = UUID.randomUUID(),
            tenantId = command.tenantId,
            customerId = command.customerId,
            items = command.items,
            totalAmount = command.totalAmount
        )
        
        // 2. Save events
        eventStore.save(order)
        
        // 3. Publish events to Kafka
        order.getUncommittedEvents().forEach { event ->
            eventPublisher.publish(event)
        }
        
        return order.orderId
    }
    
    fun handle(command: CancelOrderCommand) {
        // 1. Load aggregate
        val order = eventStore.load(command.orderId)
            ?: throw OrderNotFoundException(command.orderId)
        
        // 2. Execute command
        order.cancel(command.reason)
        
        // 3. Save and publish events
        eventStore.save(order)
        order.getUncommittedEvents().forEach { event ->
            eventPublisher.publish(event)
        }
    }
}
```

## Query Side Implementation

### Read Model 1: Order List (PostgreSQL)

```kotlin
@Entity
@Table(name = "order_list_view")
data class OrderListView(
    @Id
    val orderId: UUID,
    val tenantId: UUID,
    val customerId: UUID,
    val customerName: String,
    val totalAmount: BigDecimal,
    val currency: String,
    val status: String,
    val itemCount: Int,
    val createdAt: Instant,
    val updatedAt: Instant
)

@Service
class OrderListProjection(
    private val repository: OrderListViewRepository,
    private val customerService: CustomerService
) {
    
    @KafkaListener(topics = ["orders.events"], groupId = "order-list-projection")
    fun handleEvent(event: OrderEvent) {
        when (event) {
            is OrderCreatedEvent -> handleOrderCreated(event)
            is OrderCancelledEvent -> handleOrderCancelled(event)
            is OrderShippedEvent -> handleOrderShipped(event)
        }
    }
    
    private fun handleOrderCreated(event: OrderCreatedEvent) {
        val customer = customerService.getCustomer(event.customerId)
        
        val view = OrderListView(
            orderId = event.orderId,
            tenantId = event.tenantId,
            customerId = event.customerId,
            customerName = customer.name,
            totalAmount = event.totalAmount.amount,
            currency = event.totalAmount.currency.currencyCode,
            status = "PENDING",
            itemCount = event.items.size,
            createdAt = event.occurredAt,
            updatedAt = event.occurredAt
        )
        
        repository.save(view)
    }
    
    private fun handleOrderCancelled(event: OrderCancelledEvent) {
        repository.findById(event.orderId).ifPresent { view ->
            view.status = "CANCELLED"
            view.updatedAt = event.occurredAt
            repository.save(view)
        }
    }
}
```

### Read Model 2: Order Search (Elasticsearch)

```kotlin
@Document(indexName = "orders")
data class OrderSearchDocument(
    @Id
    val orderId: String,
    val tenantId: String,
    val customerId: String,
    val customerName: String,
    val customerEmail: String,
    val items: List<OrderItemDocument>,
    val totalAmount: Double,
    val currency: String,
    val status: String,
    val tags: List<String>,
    val createdAt: Instant,
    @Field(type = FieldType.Text, analyzer = "standard")
    val searchText: String // Combined searchable text
)

@Service
class OrderSearchProjection(
    private val elasticsearchRepository: OrderSearchRepository,
    private val customerService: CustomerService
) {
    
    @KafkaListener(topics = ["orders.events"], groupId = "order-search-projection")
    fun handleEvent(event: OrderEvent) {
        when (event) {
            is OrderCreatedEvent -> handleOrderCreated(event)
            is OrderCancelledEvent -> handleOrderCancelled(event)
        }
    }
    
    private fun handleOrderCreated(event: OrderCreatedEvent) {
        val customer = customerService.getCustomer(event.customerId)
        
        val searchText = buildSearchText(event, customer)
        
        val document = OrderSearchDocument(
            orderId = event.orderId.toString(),
            tenantId = event.tenantId.toString(),
            customerId = event.customerId.toString(),
            customerName = customer.name,
            customerEmail = customer.email,
            items = event.items.map { it.toDocument() },
            totalAmount = event.totalAmount.amount.toDouble(),
            currency = event.totalAmount.currency.currencyCode,
            status = "PENDING",
            tags = extractTags(event),
            createdAt = event.occurredAt,
            searchText = searchText
        )
        
        elasticsearchRepository.save(document)
    }
    
    private fun buildSearchText(event: OrderCreatedEvent, customer: Customer): String {
        return listOf(
            event.orderId.toString(),
            customer.name,
            customer.email,
            event.items.joinToString(" ") { it.productName }
        ).joinToString(" ")
    }
}
```

### Read Model 3: Order Statistics (Redis)

```kotlin
@Service
class OrderStatisticsProjection(
    private val redisTemplate: RedisTemplate<String, String>
) {
    
    @KafkaListener(topics = ["orders.events"], groupId = "order-statistics-projection")
    fun handleEvent(event: OrderEvent) {
        when (event) {
            is OrderCreatedEvent -> handleOrderCreated(event)
            is OrderCancelledEvent -> handleOrderCancelled(event)
        }
    }
    
    private fun handleOrderCreated(event: OrderCreatedEvent) {
        val tenantKey = "stats:tenant:${event.tenantId}"
        val customerKey = "stats:customer:${event.customerId}"
        
        // Increment counters
        redisTemplate.opsForHash<String, String>().increment(tenantKey, "order_count", 1)
        redisTemplate.opsForHash<String, String>().increment(customerKey, "order_count", 1)
        
        // Add to revenue
        val amount = event.totalAmount.amount.toDouble()
        redisTemplate.opsForHash<String, String>().increment(tenantKey, "total_revenue", amount)
        redisTemplate.opsForHash<String, String>().increment(customerKey, "total_spent", amount)
        
        // Track daily orders
        val dateKey = "stats:daily:${LocalDate.now()}"
        redisTemplate.opsForHash<String, String>().increment(dateKey, "order_count", 1)
        redisTemplate.expire(dateKey, Duration.ofDays(90))
    }
}
```

## Query Services

### Order Query Service

```kotlin
@Service
class OrderQueryService(
    private val orderListRepository: OrderListViewRepository,
    private val orderSearchRepository: OrderSearchRepository,
    private val redisTemplate: RedisTemplate<String, String>
) {
    
    // Query from SQL read model
    fun getOrdersByCustomer(customerId: UUID, tenantId: UUID): List<OrderListView> {
        return orderListRepository.findByCustomerIdAndTenantId(customerId, tenantId)
    }
    
    // Query from Elasticsearch
    fun searchOrders(query: String, tenantId: UUID): List<OrderSearchDocument> {
        return orderSearchRepository.findBySearchTextAndTenantId(query, tenantId.toString())
    }
    
    // Query from Redis
    fun getOrderStatistics(tenantId: UUID): OrderStatistics {
        val key = "stats:tenant:$tenantId"
        val stats = redisTemplate.opsForHash<String, String>().entries(key)
        
        return OrderStatistics(
            orderCount = stats["order_count"]?.toLong() ?: 0,
            totalRevenue = stats["total_revenue"]?.toBigDecimal() ?: BigDecimal.ZERO
        )
    }
}
```

## Eventual Consistency

### Handling Delays

```kotlin
@RestController
@RequestMapping("/api/orders")
class OrderController(
    private val commandHandler: OrderCommandHandler,
    private val queryService: OrderQueryService
) {
    
    @PostMapping
    fun createOrder(@RequestBody command: CreateOrderCommand): ResponseEntity<CreateOrderResponse> {
        val orderId = commandHandler.handle(command)
        
        // Return 202 Accepted with location header
        return ResponseEntity
            .accepted()
            .location(URI.create("/api/orders/$orderId"))
            .body(CreateOrderResponse(orderId, "Order is being processed"))
    }
    
    @GetMapping("/{orderId}")
    fun getOrder(@PathVariable orderId: UUID): ResponseEntity<OrderListView> {
        val order = queryService.getOrder(orderId)
        
        return if (order != null) {
            ResponseEntity.ok(order)
        } else {
            // Order may not be in read model yet
            ResponseEntity.status(HttpStatus.NOT_FOUND)
                .header("Retry-After", "1") // Retry after 1 second
                .build()
        }
    }
}
```

## Projection Rebuilding

### Rebuild All Projections

```kotlin
@Service
class ProjectionRebuilder(
    private val kafkaConsumer: KafkaConsumer<String, OrderEvent>,
    private val projections: List<OrderProjection>
) {
    
    fun rebuildAll() {
        logger.info("Starting projection rebuild")
        
        // 1. Clear all read models
        projections.forEach { it.clear() }
        
        // 2. Replay all events from beginning
        val topic = "orders.events"
        val partitions = kafkaConsumer.partitionsFor(topic)
            .map { TopicPartition(topic, it.partition()) }
        
        kafkaConsumer.assign(partitions)
        kafkaConsumer.seekToBeginning(partitions)
        
        var processedCount = 0
        while (true) {
            val records = kafkaConsumer.poll(Duration.ofMillis(100))
            if (records.isEmpty) break
            
            records.forEach { record ->
                projections.forEach { projection ->
                    projection.handle(record.value())
                }
                processedCount++
            }
            
            if (processedCount % 1000 == 0) {
                logger.info("Processed $processedCount events")
            }
        }
        
        logger.info("Projection rebuild complete: $processedCount events processed")
    }
}
```

## Best Practices

1. **Design for eventual consistency**: UI should handle delays
2. **Use multiple read models**: Optimize for different query patterns
3. **Implement idempotent projections**: Handle duplicate events
4. **Monitor projection lag**: Track time between write and read
5. **Support projection rebuilding**: Enable full replay from events
6. **Version read models**: Support schema evolution
7. **Cache frequently accessed data**: Use Redis for hot data
8. **Partition projections**: Scale read side independently
9. **Handle out-of-order events**: Use event timestamps
10. **Test projection logic**: Verify state reconstruction

## Related Topics

- [Kafka Fundamentals](./kafka-fundamentals.md)
- [Event Sourcing](./event-sourcing.md)
- [Kafka Streams](./kafka-streams.md)
- [Event Schema Design](./event-schema-design.md)
