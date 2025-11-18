# Outbox Pattern

## Overview

The Outbox Pattern ensures atomicity between database writes and message publishing by writing events to an "outbox" table in the same database transaction, then publishing them to Kafka asynchronously. This solves the dual-write problem in distributed systems.

## The Dual-Write Problem

### Problem Statement

When you need to update a database AND publish an event, you face a consistency challenge:

```kotlin
// ❌ Problematic: Two separate operations
fun createOrder(command: CreateOrderCommand) {
    // 1. Write to database
    val order = orderRepository.save(Order(...))
    
    // 2. Publish to Kafka
    kafkaProducer.send(OrderCreatedEvent(...))
    
    // What if Kafka fails? Database is updated but no event published!
    // What if database fails after Kafka succeeds? Event published but no data!
}
```

**Failure Scenarios**:

- Database succeeds, Kafka fails → Data inconsistency
- Kafka succeeds, database fails → Orphaned events
- Network partition between operations → Partial failure

## Outbox Pattern Solution

### Architecture

```
┌─────────────────────────────────────────┐
│         Application Service             │
│  ┌───────────────────────────────────┐  │
│  │  1. Save Entity                   │  │
│  │  2. Write Event to Outbox Table   │  │
│  │     (Same Transaction)            │  │
│  └───────────────────────────────────┘  │
└─────────────────────────────────────────┘
                  │
                  ▼
┌─────────────────────────────────────────┐
│           Database                      │
│  ┌──────────────┐  ┌─────────────────┐ │
│  │ Orders Table │  │  Outbox Table   │ │
│  └──────────────┘  └─────────────────┘ │
└─────────────────────────────────────────┘
                  │
                  ▼
┌─────────────────────────────────────────┐
│      Outbox Publisher (Polling)         │
│  1. Read unpublished events             │
│  2. Publish to Kafka                    │
│  3. Mark as published                   │
└─────────────────────────────────────────┘
                  │
                  ▼
┌─────────────────────────────────────────┐
│            Kafka                        │
└─────────────────────────────────────────┘
```

## Implementation

### 1. Outbox Table Schema

```sql
CREATE TABLE outbox (
    id UUID PRIMARY KEY,
    aggregate_id UUID NOT NULL,
    aggregate_type VARCHAR(255) NOT NULL,
    event_type VARCHAR(255) NOT NULL,
    payload JSONB NOT NULL,
    tenant_id UUID NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    published BOOLEAN NOT NULL DEFAULT FALSE,
    published_at TIMESTAMP,
    retry_count INT NOT NULL DEFAULT 0,
    last_error TEXT,
    INDEX idx_outbox_published (published, created_at),
    INDEX idx_outbox_tenant (tenant_id, published)
);
```

### 2. Outbox Entity

```kotlin
@Entity
@Table(name = "outbox")
data class OutboxEvent(
    @Id
    val id: UUID = UUID.randomUUID(),
    
    @Column(name = "aggregate_id", nullable = false)
    val aggregateId: UUID,
    
    @Column(name = "aggregate_type", nullable = false)
    val aggregateType: String,
    
    @Column(name = "event_type", nullable = false)
    val eventType: String,
    
    @Column(name = "payload", nullable = false, columnDefinition = "jsonb")
    val payload: String,
    
    @Column(name = "tenant_id", nullable = false)
    val tenantId: UUID,
    
    @Column(name = "created_at", nullable = false)
    val createdAt: Instant = Instant.now(),
    
    @Column(name = "published", nullable = false)
    var published: Boolean = false,
    
    @Column(name = "published_at")
    var publishedAt: Instant? = null,
    
    @Column(name = "retry_count", nullable = false)
    var retryCount: Int = 0,
    
    @Column(name = "last_error", columnDefinition = "text")
    var lastError: String? = null
)
```

### 3. Service with Outbox

```kotlin
@Service
class OrderService(
    private val orderRepository: OrderRepository,
    private val outboxRepository: OutboxEventRepository,
    private val objectMapper: ObjectMapper
) {
    
    @Transactional
    fun createOrder(command: CreateOrderCommand): Order {
        // 1. Create order entity
        val order = Order(
            orderId = UUID.randomUUID(),
            customerId = command.customerId,
            items = command.items,
            totalAmount = command.totalAmount,
            status = OrderStatus.PENDING,
            tenantId = command.tenantId
        )
        
        // 2. Save order to database
        orderRepository.save(order)
        
        // 3. Create domain event
        val event = OrderCreatedEvent(
            eventId = UUID.randomUUID(),
            eventType = "OrderCreated",
            eventVersion = 1,
            occurredAt = Instant.now(),
            tenantId = command.tenantId,
            aggregateId = order.orderId,
            aggregateType = "Order",
            order = order.toOrderData()
        )
        
        // 4. Write event to outbox table (same transaction)
        val outboxEvent = OutboxEvent(
            aggregateId = order.orderId,
            aggregateType = "Order",
            eventType = "OrderCreated",
            payload = objectMapper.writeValueAsString(event),
            tenantId = command.tenantId
        )
        outboxRepository.save(outboxEvent)
        
        // Both operations succeed or fail together!
        return order
    }
}
```

### 4. Outbox Publisher (Polling)

```kotlin
@Service
class OutboxPublisher(
    private val outboxRepository: OutboxEventRepository,
    private val kafkaProducer: KafkaProducer<String, String>,
    private val objectMapper: ObjectMapper
) {
    
    private val logger = LoggerFactory.getLogger(javaClass)
    
    @Scheduled(fixedDelay = 1000) // Poll every second
    @Transactional
    fun publishPendingEvents() {
        val pendingEvents = outboxRepository.findByPublishedFalseOrderByCreatedAtAsc(
            PageRequest.of(0, 100)
        )
        
        if (pendingEvents.isEmpty()) return
        
        logger.info("Publishing ${pendingEvents.size} pending outbox events")
        
        pendingEvents.forEach { outboxEvent ->
            try {
                // Publish to Kafka
                val topic = "${outboxEvent.aggregateType.lowercase()}.${outboxEvent.eventType.lowercase()}"
                val record = ProducerRecord(
                    topic,
                    outboxEvent.aggregateId.toString(),
                    outboxEvent.payload
                )
                
                // Synchronous send for reliability
                val metadata = kafkaProducer.send(record).get(5, TimeUnit.SECONDS)
                
                // Mark as published
                outboxEvent.published = true
                outboxEvent.publishedAt = Instant.now()
                outboxRepository.save(outboxEvent)
                
                logger.info("Published event ${outboxEvent.id} to ${metadata.topic()} partition ${metadata.partition()}")
                
            } catch (e: Exception) {
                logger.error("Failed to publish outbox event ${outboxEvent.id}", e)
                
                // Update retry count and error
                outboxEvent.retryCount++
                outboxEvent.lastError = e.message
                outboxRepository.save(outboxEvent)
                
                // Alert if too many retries
                if (outboxEvent.retryCount > 5) {
                    alertService.sendAlert(
                        severity = AlertSeverity.CRITICAL,
                        message = "Outbox event ${outboxEvent.id} failed after ${outboxEvent.retryCount} retries"
                    )
                }
            }
        }
    }
}
```

### 5. Change Data Capture (CDC) Alternative

Instead of polling, use Debezium to capture changes from the outbox table.

```yaml
# Debezium connector configuration
name: order-service-outbox-connector
config:
  connector.class: io.debezium.connector.postgresql.PostgresConnector
  database.hostname: localhost
  database.port: 5432
  database.user: debezium
  database.password: secret
  database.dbname: orders
  database.server.name: order-service
  
  # Only capture outbox table
  table.include.list: public.outbox
  
  # Outbox event router transformation
  transforms: outbox
  transforms.outbox.type: io.debezium.transforms.outbox.EventRouter
  transforms.outbox.table.field.event.id: id
  transforms.outbox.table.field.event.key: aggregate_id
  transforms.outbox.table.field.event.type: event_type
  transforms.outbox.table.field.event.payload: payload
  transforms.outbox.table.field.event.timestamp: created_at
  transforms.outbox.route.topic.replacement: ${routedByValue}.${eventType}
  
  # Delete outbox records after publishing
  transforms.outbox.table.op.invalid.behavior: warn
```

## Advanced Patterns

### Partitioned Outbox

For high throughput, partition the outbox table.

```sql
CREATE TABLE outbox (
    id UUID NOT NULL,
    partition_key INT NOT NULL,
    aggregate_id UUID NOT NULL,
    -- ... other fields
    PRIMARY KEY (partition_key, id)
) PARTITION BY HASH (partition_key);

CREATE TABLE outbox_p0 PARTITION OF outbox FOR VALUES WITH (MODULUS 4, REMAINDER 0);
CREATE TABLE outbox_p1 PARTITION OF outbox FOR VALUES WITH (MODULUS 4, REMAINDER 1);
CREATE TABLE outbox_p2 PARTITION OF outbox FOR VALUES WITH (MODULUS 4, REMAINDER 2);
CREATE TABLE outbox_p3 PARTITION OF outbox FOR VALUES WITH (MODULUS 4, REMAINDER 3);
```

```kotlin
@Service
class PartitionedOutboxPublisher(
    private val outboxRepository: OutboxEventRepository,
    private val kafkaProducer: KafkaProducer<String, String>,
    private val partitionCount: Int = 4
) {
    
    @Scheduled(fixedDelay = 1000)
    fun publishPendingEvents() {
        // Process each partition in parallel
        (0 until partitionCount).toList().parallelStream().forEach { partition ->
            publishPartition(partition)
        }
    }
    
    private fun publishPartition(partition: Int) {
        val pendingEvents = outboxRepository.findByPartitionKeyAndPublishedFalse(
            partition,
            PageRequest.of(0, 100)
        )
        
        pendingEvents.forEach { event ->
            // Publish event...
        }
    }
}
```

### Outbox with Saga Pattern

Combine outbox with saga for distributed transactions.

```kotlin
@Service
class OrderSagaService(
    private val orderRepository: OrderRepository,
    private val outboxRepository: OutboxEventRepository
) {
    
    @Transactional
    fun startOrderSaga(command: CreateOrderCommand): Order {
        // 1. Create order
        val order = Order(
            orderId = UUID.randomUUID(),
            customerId = command.customerId,
            status = OrderStatus.PENDING_PAYMENT,
            tenantId = command.tenantId
        )
        orderRepository.save(order)
        
        // 2. Write saga events to outbox
        val sagaId = UUID.randomUUID()
        
        // Event 1: Reserve inventory
        outboxRepository.save(OutboxEvent(
            aggregateId = order.orderId,
            aggregateType = "Order",
            eventType = "ReserveInventory",
            payload = objectMapper.writeValueAsString(
                ReserveInventoryCommand(sagaId, order.orderId, order.items)
            ),
            tenantId = command.tenantId
        ))
        
        // Event 2: Process payment
        outboxRepository.save(OutboxEvent(
            aggregateId = order.orderId,
            aggregateType = "Order",
            eventType = "ProcessPayment",
            payload = objectMapper.writeValueAsString(
                ProcessPaymentCommand(sagaId, order.orderId, order.totalAmount)
            ),
            tenantId = command.tenantId
        ))
        
        return order
    }
}
```

## Monitoring and Maintenance

### Outbox Metrics

```kotlin
@Component
class OutboxMetrics(private val meterRegistry: MeterRegistry) {
    
    fun recordPublished(eventType: String) {
        Counter.builder("outbox.events.published")
            .tag("event_type", eventType)
            .register(meterRegistry)
            .increment()
    }
    
    fun recordFailed(eventType: String, error: String) {
        Counter.builder("outbox.events.failed")
            .tag("event_type", eventType)
            .tag("error", error)
            .register(meterRegistry)
            .increment()
    }
    
    @Scheduled(fixedDelay = 60000)
    fun recordPendingCount() {
        val count = outboxRepository.countByPublishedFalse()
        Gauge.builder("outbox.events.pending", count) { it.toDouble() }
            .register(meterRegistry)
    }
}
```

### Cleanup Old Events

```kotlin
@Service
class OutboxCleanup(
    private val outboxRepository: OutboxEventRepository
) {
    
    @Scheduled(cron = "0 0 2 * * *") // Daily at 2 AM
    @Transactional
    fun cleanupOldEvents() {
        val cutoffDate = Instant.now().minus(7, ChronoUnit.DAYS)
        val deleted = outboxRepository.deleteByPublishedTrueAndPublishedAtBefore(cutoffDate)
        logger.info("Deleted $deleted old outbox events")
    }
}
```

## Best Practices

1. **Use transactions**: Ensure atomicity between entity and outbox
2. **Poll frequently**: Minimize delay between write and publish
3. **Handle failures**: Implement retry logic with exponential backoff
4. **Monitor lag**: Track time between creation and publishing
5. **Clean up**: Delete old published events regularly
6. **Use CDC when possible**: Debezium is more efficient than polling
7. **Partition for scale**: Use partitioned outbox for high throughput
8. **Include metadata**: Store tenant ID, correlation ID, etc.
9. **Test failure scenarios**: Simulate database/Kafka failures
10. **Alert on stuck events**: Notify when events aren't publishing

## Comparison with Alternatives

| Approach | Atomicity | Complexity | Performance | Reliability |
|----------|-----------|------------|-------------|-------------|
| **Outbox Pattern** | ✅ Yes | Medium | Good | Excellent |
| **2PC (Two-Phase Commit)** | ✅ Yes | High | Poor | Good |
| **Saga Pattern** | ❌ Eventual | High | Good | Good |
| **Dual Write** | ❌ No | Low | Excellent | Poor |
| **Transaction Log Tailing** | ✅ Yes | Low | Excellent | Excellent |

## Related Topics

- [Kafka Fundamentals](./kafka-fundamentals.md)
- [Idempotency and Exactly-Once](./idempotency-exactly-once.md)
- [Saga Pattern](./saga-pattern.md)
- [Event Sourcing](./event-sourcing.md)
