# Event Sourcing with Kafka

## Overview

Event Sourcing is a pattern where state changes are stored as a sequence of events rather than just the current state. Kafka is an ideal platform for event sourcing due to its durable, ordered, and replayable event log.

## Core Concepts

### Event Store

- Kafka topics serve as the event store
- Events are immutable and append-only
- Complete history is preserved
- State is derived by replaying events

### Aggregate

- Domain entity whose state is built from events
- Each aggregate has its own event stream (partition)
- Aggregate ID is the partition key

### Event

- Represents a state change that occurred
- Immutable once published
- Contains all data needed to reconstruct state

## Implementation

### Event Design

```kotlin
sealed interface OrderEvent : DomainEvent {
    val orderId: UUID
}

data class OrderCreatedEvent(
    override val eventId: UUID = UUID.randomUUID(),
    override val eventType: String = "OrderCreated",
    override val eventVersion: Int = 1,
    override val occurredAt: Instant = Instant.now(),
    override val tenantId: UUID,
    override val aggregateId: UUID,
    override val orderId: UUID,
    val customerId: UUID,
    val items: List<OrderItem>,
    val totalAmount: Money
) : OrderEvent

data class OrderPaidEvent(
    override val eventId: UUID = UUID.randomUUID(),
    override val eventType: String = "OrderPaid",
    override val eventVersion: Int = 1,
    override val occurredAt: Instant = Instant.now(),
    override val tenantId: UUID,
    override val aggregateId: UUID,
    override val orderId: UUID,
    val paymentId: UUID,
    val amount: Money
) : OrderEvent

data class OrderShippedEvent(
    override val eventId: UUID = UUID.randomUUID(),
    override val eventType: String = "OrderShipped",
    override val eventVersion: Int = 1,
    override val occurredAt: Instant = Instant.now(),
    override val tenantId: UUID,
    override val aggregateId: UUID,
    override val orderId: UUID,
    val trackingNumber: String,
    val carrier: String
) : OrderEvent
```

### Aggregate Root

```kotlin
class Order private constructor(
    val orderId: UUID,
    val tenantId: UUID,
    private val uncommittedEvents: MutableList<OrderEvent> = mutableListOf()
) {
    var customerId: UUID? = null
        private set
    var items: List<OrderItem> = emptyList()
        private set
    var totalAmount: Money? = null
        private set
    var status: OrderStatus = OrderStatus.PENDING
        private set
    var paymentId: UUID? = null
        private set
    var trackingNumber: String? = null
        private set
    
    companion object {
        // Create new aggregate
        fun create(
            orderId: UUID,
            tenantId: UUID,
            customerId: UUID,
            items: List<OrderItem>,
            totalAmount: Money
        ): Order {
            val order = Order(orderId, tenantId)
            order.applyEvent(OrderCreatedEvent(
                tenantId = tenantId,
                aggregateId = orderId,
                orderId = orderId,
                customerId = customerId,
                items = items,
                totalAmount = totalAmount
            ))
            return order
        }
        
        // Rebuild from events
        fun fromEvents(events: List<OrderEvent>): Order {
            require(events.isNotEmpty()) { "Cannot rebuild order from empty event list" }
            
            val firstEvent = events.first() as OrderCreatedEvent
            val order = Order(firstEvent.orderId, firstEvent.tenantId)
            
            events.forEach { event ->
                order.apply(event)
            }
            
            return order
        }
    }
    
    // Command methods
    fun markAsPaid(paymentId: UUID, amount: Money) {
        require(status == OrderStatus.PENDING) { "Order must be pending to mark as paid" }
        require(amount == totalAmount) { "Payment amount must match order total" }
        
        applyEvent(OrderPaidEvent(
            tenantId = tenantId,
            aggregateId = orderId,
            orderId = orderId,
            paymentId = paymentId,
            amount = amount
        ))
    }
    
    fun ship(trackingNumber: String, carrier: String) {
        require(status == OrderStatus.PAID) { "Order must be paid before shipping" }
        
        applyEvent(OrderShippedEvent(
            tenantId = tenantId,
            aggregateId = orderId,
            orderId = orderId,
            trackingNumber = trackingNumber,
            carrier = carrier
        ))
    }
    
    // Apply event and add to uncommitted
    private fun applyEvent(event: OrderEvent) {
        apply(event)
        uncommittedEvents.add(event)
    }
    
    // Apply event to update state
    private fun apply(event: OrderEvent) {
        when (event) {
            is OrderCreatedEvent -> {
                customerId = event.customerId
                items = event.items
                totalAmount = event.totalAmount
                status = OrderStatus.PENDING
            }
            is OrderPaidEvent -> {
                paymentId = event.paymentId
                status = OrderStatus.PAID
            }
            is OrderShippedEvent -> {
                trackingNumber = event.trackingNumber
                status = OrderStatus.SHIPPED
            }
        }
    }
    
    fun getUncommittedEvents(): List<OrderEvent> = uncommittedEvents.toList()
    
    fun markEventsAsCommitted() {
        uncommittedEvents.clear()
    }
}

enum class OrderStatus {
    PENDING, PAID, SHIPPED, DELIVERED, CANCELLED
}
```

### Event Store Repository

```kotlin
@Repository
class OrderEventStore(
    private val kafkaProducer: KafkaProducer<String, OrderEvent>,
    private val kafkaConsumer: KafkaConsumer<String, OrderEvent>,
    private val topic: String = "orders.events"
) {
    
    fun save(order: Order) {
        val events = order.getUncommittedEvents()
        
        events.forEach { event ->
            val record = ProducerRecord(
                topic,
                order.orderId.toString(), // Partition key
                event
            )
            kafkaProducer.send(record).get() // Synchronous for reliability
        }
        
        order.markEventsAsCommitted()
    }
    
    fun load(orderId: UUID): Order? {
        val events = loadEvents(orderId)
        return if (events.isEmpty()) null else Order.fromEvents(events)
    }
    
    private fun loadEvents(orderId: UUID): List<OrderEvent> {
        val events = mutableListOf<OrderEvent>()
        
        // Get partition for this order ID
        val partitions = kafkaConsumer.partitionsFor(topic)
        val partition = Math.abs(orderId.hashCode()) % partitions.size
        
        val topicPartition = TopicPartition(topic, partition)
        kafkaConsumer.assign(listOf(topicPartition))
        kafkaConsumer.seekToBeginning(listOf(topicPartition))
        
        while (true) {
            val records = kafkaConsumer.poll(Duration.ofMillis(100))
            if (records.isEmpty) break
            
            records
                .filter { it.key() == orderId.toString() }
                .forEach { events.add(it.value()) }
        }
        
        return events.sortedBy { it.occurredAt }
    }
}
```

### Application Service

```kotlin
@Service
class OrderApplicationService(
    private val eventStore: OrderEventStore
) {
    
    fun createOrder(command: CreateOrderCommand): UUID {
        val order = Order.create(
            orderId = UUID.randomUUID(),
            tenantId = command.tenantId,
            customerId = command.customerId,
            items = command.items,
            totalAmount = command.totalAmount
        )
        
        eventStore.save(order)
        return order.orderId
    }
    
    fun markOrderAsPaid(command: MarkOrderAsPaidCommand) {
        val order = eventStore.load(command.orderId)
            ?: throw OrderNotFoundException(command.orderId)
        
        order.markAsPaid(command.paymentId, command.amount)
        eventStore.save(order)
    }
    
    fun shipOrder(command: ShipOrderCommand) {
        val order = eventStore.load(command.orderId)
            ?: throw OrderNotFoundException(command.orderId)
        
        order.ship(command.trackingNumber, command.carrier)
        eventStore.save(order)
    }
}
```

## Snapshots

For aggregates with many events, use snapshots to improve performance.

```kotlin
@Entity
@Table(name = "order_snapshots")
data class OrderSnapshot(
    @Id
    val orderId: UUID,
    val tenantId: UUID,
    val customerId: UUID,
    @Column(columnDefinition = "jsonb")
    val items: String, // JSON
    val totalAmount: BigDecimal,
    val currency: String,
    val status: OrderStatus,
    val paymentId: UUID?,
    val trackingNumber: String?,
    val version: Long, // Event count
    val snapshotAt: Instant = Instant.now()
)

@Repository
class OrderEventStoreWithSnapshots(
    private val kafkaProducer: KafkaProducer<String, OrderEvent>,
    private val kafkaConsumer: KafkaConsumer<String, OrderEvent>,
    private val snapshotRepository: OrderSnapshotRepository,
    private val snapshotInterval: Int = 100 // Snapshot every 100 events
) {
    
    fun load(orderId: UUID): Order? {
        // 1. Load latest snapshot
        val snapshot = snapshotRepository.findById(orderId).orElse(null)
        
        // 2. Load events after snapshot
        val events = if (snapshot != null) {
            loadEventsSince(orderId, snapshot.version)
        } else {
            loadEvents(orderId)
        }
        
        if (snapshot == null && events.isEmpty()) return null
        
        // 3. Rebuild from snapshot + events
        val order = if (snapshot != null) {
            Order.fromSnapshot(snapshot)
        } else {
            Order.fromEvents(events.take(1))
        }
        
        events.drop(if (snapshot != null) 0 else 1).forEach { event ->
            order.apply(event)
        }
        
        return order
    }
    
    fun save(order: Order) {
        val events = order.getUncommittedEvents()
        
        // Save events to Kafka
        events.forEach { event ->
            kafkaProducer.send(ProducerRecord(topic, order.orderId.toString(), event)).get()
        }
        
        order.markEventsAsCommitted()
        
        // Create snapshot if needed
        val currentVersion = loadEventCount(order.orderId)
        if (currentVersion % snapshotInterval == 0L) {
            createSnapshot(order, currentVersion)
        }
    }
    
    private fun createSnapshot(order: Order, version: Long) {
        val snapshot = OrderSnapshot(
            orderId = order.orderId,
            tenantId = order.tenantId,
            customerId = order.customerId!!,
            items = objectMapper.writeValueAsString(order.items),
            totalAmount = order.totalAmount!!.amount,
            currency = order.totalAmount!!.currency.currencyCode,
            status = order.status,
            paymentId = order.paymentId,
            trackingNumber = order.trackingNumber,
            version = version
        )
        snapshotRepository.save(snapshot)
    }
}
```

## Best Practices

1. **Use Kafka compaction**: Enable log compaction for snapshot topics
2. **Partition by aggregate ID**: Ensure ordering within aggregate
3. **Version events**: Include version number for schema evolution
4. **Snapshot regularly**: Balance between performance and storage
5. **Handle event versioning**: Support multiple event versions
6. **Test event replay**: Verify state reconstruction
7. **Monitor event lag**: Track time to rebuild aggregates
8. **Use idempotent handlers**: Handle duplicate events
9. **Implement upcasting**: Convert old events to new schema
10. **Document event schemas**: Maintain event catalog

## Related Topics

- [Kafka Fundamentals](./kafka-fundamentals.md)
- [Event Schema Design](./event-schema-design.md)
- [CQRS with Kafka](./cqrs-kafka.md)
- [Outbox Pattern](./outbox-pattern.md)
