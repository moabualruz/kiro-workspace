# Idempotency and Exactly-Once Semantics

## Overview

Idempotency and exactly-once semantics are critical for building reliable event-driven systems. This guide covers patterns and implementations for ensuring messages are processed exactly once, even in the face of failures and retries.

## Message Delivery Semantics

### At-Most-Once

- Messages may be lost but never duplicated
- Fastest but least reliable
- Use case: Metrics, logs where occasional loss is acceptable

### At-Least-Once (Default)

- Messages are never lost but may be duplicated
- Requires idempotent processing
- Most common in production systems

### Exactly-Once

- Messages are neither lost nor duplicated
- Highest reliability but more complex
- Required for financial transactions, inventory management

## Producer Idempotence

### Enabling Idempotent Producer

Kafka producers can be configured to prevent duplicate messages within a single partition.

```kotlin
val props = Properties().apply {
    put(ProducerConfig.BOOTSTRAP_SERVERS_CONFIG, "localhost:9092")
    put(ProducerConfig.KEY_SERIALIZER_CLASS_CONFIG, StringSerializer::class.java.name)
    put(ProducerConfig.VALUE_SERIALIZER_CLASS_CONFIG, JsonSerializer::class.java.name)
    
    // Enable idempotence
    put(ProducerConfig.ENABLE_IDEMPOTENCE_CONFIG, true)
    
    // Required for idempotence
    put(ProducerConfig.ACKS_CONFIG, "all")
    put(ProducerConfig.RETRIES_CONFIG, Int.MAX_VALUE)
    put(ProducerConfig.MAX_IN_FLIGHT_REQUESTS_PER_CONNECTION, 5)
}

val producer = KafkaProducer<String, DomainEvent>(props)
```

**How It Works**:

- Producer assigns a sequence number to each message
- Broker tracks sequence numbers per producer
- Duplicate messages (same sequence number) are rejected
- Guarantees exactly-once delivery to a single partition

**Limitations**:

- Only prevents duplicates from producer retries
- Does not prevent application-level duplicates
- Only works within a single producer session

## Consumer Idempotence Patterns

### Pattern 1: Idempotent Operations

Design operations to be naturally idempotent.

```kotlin
// ❌ Not idempotent
fun processPayment(event: PaymentProcessedEvent) {
    val account = accountRepository.findById(event.accountId)
    account.balance += event.amount  // Adding twice = wrong balance
    accountRepository.save(account)
}

// ✅ Idempotent
fun processPayment(event: PaymentProcessedEvent) {
    val account = accountRepository.findById(event.accountId)
    
    // Check if already processed
    if (account.processedPayments.contains(event.paymentId)) {
        logger.info("Payment ${event.paymentId} already processed, skipping")
        return
    }
    
    account.balance += event.amount
    account.processedPayments.add(event.paymentId)
    accountRepository.save(account)
}
```

### Pattern 2: Deduplication Table

Track processed message IDs in a database.

```kotlin
@Entity
@Table(name = "processed_events")
data class ProcessedEvent(
    @Id
    val eventId: UUID,
    val eventType: String,
    val processedAt: Instant,
    val tenantId: UUID
)

class IdempotentEventProcessor(
    private val processedEventRepository: ProcessedEventRepository,
    private val transactionTemplate: TransactionTemplate
) {
    
    fun processEvent(event: DomainEvent, handler: (DomainEvent) -> Unit) {
        transactionTemplate.execute {
            // Check if already processed
            if (processedEventRepository.existsById(event.eventId)) {
                logger.info("Event ${event.eventId} already processed, skipping")
                return@execute
            }
            
            // Process event
            handler(event)
            
            // Mark as processed
            processedEventRepository.save(
                ProcessedEvent(
                    eventId = event.eventId,
                    eventType = event.eventType,
                    processedAt = Instant.now(),
                    tenantId = event.tenantId
                )
            )
        }
    }
}

// Usage
idempotentProcessor.processEvent(orderCreatedEvent) { event ->
    // Business logic here
    orderService.createOrder(event as OrderCreatedEvent)
}
```

### Pattern 3: Unique Constraint

Use database unique constraints to prevent duplicates.

```kotlin
@Entity
@Table(
    name = "orders",
    uniqueConstraints = [
        UniqueConstraint(columnNames = ["event_id"]) // Prevent duplicate processing
    ]
)
data class Order(
    @Id
    val orderId: UUID,
    val eventId: UUID, // Event that created this order
    val customerId: UUID,
    val totalAmount: BigDecimal,
    val status: OrderStatus
)

fun processOrderCreated(event: OrderCreatedEvent) {
    try {
        val order = Order(
            orderId = event.order.orderId,
            eventId = event.eventId, // Store event ID
            customerId = event.order.customerId,
            totalAmount = event.order.totalAmount.amount,
            status = OrderStatus.PENDING
        )
        orderRepository.save(order)
    } catch (e: DataIntegrityViolationException) {
        // Duplicate event ID, already processed
        logger.info("Order for event ${event.eventId} already exists, skipping")
    }
}
```

### Pattern 4: Optimistic Locking

Use version numbers to detect concurrent updates.

```kotlin
@Entity
@Table(name = "accounts")
data class Account(
    @Id
    val accountId: UUID,
    var balance: BigDecimal,
    
    @Version
    var version: Long = 0 // Optimistic lock
)

fun processPayment(event: PaymentProcessedEvent) {
    var retries = 3
    while (retries > 0) {
        try {
            val account = accountRepository.findById(event.accountId).orElseThrow()
            
            // Check if already processed
            if (account.processedPayments.contains(event.paymentId)) {
                return
            }
            
            account.balance += event.amount
            account.processedPayments.add(event.paymentId)
            accountRepository.save(account) // Will fail if version changed
            
            return
        } catch (e: OptimisticLockException) {
            retries--
            if (retries == 0) throw e
            Thread.sleep(100) // Backoff
        }
    }
}
```

## Exactly-Once Semantics (EOS)

### Transactional Producer

Kafka transactions enable exactly-once semantics across multiple partitions.

```kotlin
val props = Properties().apply {
    put(ProducerConfig.BOOTSTRAP_SERVERS_CONFIG, "localhost:9092")
    put(ProducerConfig.KEY_SERIALIZER_CLASS_CONFIG, StringSerializer::class.java.name)
    put(ProducerConfig.VALUE_SERIALIZER_CLASS_CONFIG, JsonSerializer::class.java.name)
    
    // Enable transactions
    put(ProducerConfig.TRANSACTIONAL_ID_CONFIG, "order-service-producer-1")
    put(ProducerConfig.ENABLE_IDEMPOTENCE_CONFIG, true)
}

val producer = KafkaProducer<String, DomainEvent>(props)
producer.initTransactions()

// Send messages in a transaction
try {
    producer.beginTransaction()
    
    producer.send(ProducerRecord("orders.order.created", orderCreatedEvent))
    producer.send(ProducerRecord("inventory.stock.reserved", stockReservedEvent))
    producer.send(ProducerRecord("payments.payment.initiated", paymentInitiatedEvent))
    
    producer.commitTransaction()
} catch (e: Exception) {
    producer.abortTransaction()
    throw e
}
```

### Transactional Consumer-Producer

Process messages and produce new messages in a single transaction.

```kotlin
val consumerProps = Properties().apply {
    put(ConsumerConfig.BOOTSTRAP_SERVERS_CONFIG, "localhost:9092")
    put(ConsumerConfig.GROUP_ID_CONFIG, "order-processor")
    put(ConsumerConfig.ENABLE_AUTO_COMMIT_CONFIG, false)
    put(ConsumerConfig.ISOLATION_LEVEL_CONFIG, "read_committed") // Only read committed messages
}

val producerProps = Properties().apply {
    put(ProducerConfig.BOOTSTRAP_SERVERS_CONFIG, "localhost:9092")
    put(ProducerConfig.TRANSACTIONAL_ID_CONFIG, "order-processor-producer")
    put(ProducerConfig.ENABLE_IDEMPOTENCE_CONFIG, true)
}

val consumer = KafkaConsumer<String, OrderCreatedEvent>(consumerProps)
val producer = KafkaProducer<String, DomainEvent>(producerProps)

consumer.subscribe(listOf("orders.order.created"))
producer.initTransactions()

while (true) {
    val records = consumer.poll(Duration.ofMillis(100))
    
    if (records.isEmpty) continue
    
    try {
        producer.beginTransaction()
        
        for (record in records) {
            // Process message
            val orderConfirmedEvent = processOrder(record.value())
            
            // Produce new message
            producer.send(ProducerRecord("orders.order.confirmed", orderConfirmedEvent))
        }
        
        // Commit consumer offsets as part of transaction
        producer.sendOffsetsToTransaction(
            consumer.assignment().associate { partition ->
                TopicPartition(partition.topic(), partition.partition()) to
                OffsetAndMetadata(records.last().offset() + 1)
            },
            consumer.groupMetadata()
        )
        
        producer.commitTransaction()
    } catch (e: Exception) {
        producer.abortTransaction()
        logger.error("Transaction failed, will retry", e)
    }
}
```

## Database + Kafka Transactions

### Outbox Pattern (Recommended)

Ensure atomicity between database writes and Kafka messages.

```kotlin
@Entity
@Table(name = "outbox")
data class OutboxEvent(
    @Id
    val id: UUID = UUID.randomUUID(),
    val aggregateId: UUID,
    val aggregateType: String,
    val eventType: String,
    val payload: String, // JSON
    val tenantId: UUID,
    val createdAt: Instant = Instant.now(),
    var published: Boolean = false,
    var publishedAt: Instant? = null
)

@Service
class OrderService(
    private val orderRepository: OrderRepository,
    private val outboxRepository: OutboxEventRepository,
    private val transactionTemplate: TransactionTemplate
) {
    
    fun createOrder(command: CreateOrderCommand): Order {
        return transactionTemplate.execute {
            // 1. Create order in database
            val order = Order(
                orderId = UUID.randomUUID(),
                customerId = command.customerId,
                items = command.items,
                totalAmount = command.totalAmount,
                status = OrderStatus.PENDING
            )
            orderRepository.save(order)
            
            // 2. Write event to outbox table (same transaction)
            val event = OrderCreatedEvent(
                tenantId = command.tenantId,
                aggregateId = order.orderId,
                order = order.toOrderData()
            )
            
            outboxRepository.save(
                OutboxEvent(
                    aggregateId = order.orderId,
                    aggregateType = "Order",
                    eventType = "OrderCreated",
                    payload = objectMapper.writeValueAsString(event),
                    tenantId = command.tenantId
                )
            )
            
            order
        }!!
    }
}

// Separate process publishes outbox events to Kafka
@Service
class OutboxPublisher(
    private val outboxRepository: OutboxEventRepository,
    private val producer: KafkaProducer<String, String>
) {
    
    @Scheduled(fixedDelay = 1000) // Every second
    fun publishPendingEvents() {
        val pendingEvents = outboxRepository.findByPublishedFalse(PageRequest.of(0, 100))
        
        pendingEvents.forEach { outboxEvent ->
            try {
                val topic = "${outboxEvent.aggregateType.lowercase()}.${outboxEvent.eventType.lowercase()}"
                val record = ProducerRecord(topic, outboxEvent.aggregateId.toString(), outboxEvent.payload)
                
                producer.send(record).get() // Synchronous send
                
                // Mark as published
                outboxEvent.published = true
                outboxEvent.publishedAt = Instant.now()
                outboxRepository.save(outboxEvent)
                
            } catch (e: Exception) {
                logger.error("Failed to publish outbox event ${outboxEvent.id}", e)
            }
        }
    }
}
```

### Change Data Capture (CDC)

Use Debezium to capture database changes and publish to Kafka.

```yaml
# Debezium connector configuration
name: order-service-connector
config:
  connector.class: io.debezium.connector.postgresql.PostgresConnector
  database.hostname: localhost
  database.port: 5432
  database.user: debezium
  database.password: secret
  database.dbname: orders
  database.server.name: order-service
  table.include.list: public.outbox
  transforms: outbox
  transforms.outbox.type: io.debezium.transforms.outbox.EventRouter
  transforms.outbox.table.field.event.id: id
  transforms.outbox.table.field.event.key: aggregate_id
  transforms.outbox.table.field.event.type: event_type
  transforms.outbox.table.field.event.payload: payload
  transforms.outbox.route.topic.replacement: ${routedByValue}.${eventType}
```

## Idempotency Keys

### Client-Generated Idempotency Keys

Clients provide idempotency keys for API requests.

```kotlin
@RestController
@RequestMapping("/api/orders")
class OrderController(
    private val orderService: OrderService,
    private val idempotencyService: IdempotencyService
) {
    
    @PostMapping
    fun createOrder(
        @RequestBody command: CreateOrderCommand,
        @RequestHeader("Idempotency-Key") idempotencyKey: String
    ): ResponseEntity<Order> {
        // Check if request already processed
        val existingResult = idempotencyService.getResult<Order>(idempotencyKey)
        if (existingResult != null) {
            return ResponseEntity.ok(existingResult)
        }
        
        // Process request
        val order = orderService.createOrder(command)
        
        // Store result
        idempotencyService.storeResult(idempotencyKey, order, Duration.ofHours(24))
        
        return ResponseEntity.status(HttpStatus.CREATED).body(order)
    }
}

@Service
class IdempotencyService(
    private val redisTemplate: RedisTemplate<String, String>,
    private val objectMapper: ObjectMapper
) {
    
    fun <T> getResult(idempotencyKey: String): T? {
        val json = redisTemplate.opsForValue().get("idempotency:$idempotencyKey")
        return json?.let { objectMapper.readValue(it, object : TypeReference<T>() {}) }
    }
    
    fun <T> storeResult(idempotencyKey: String, result: T, ttl: Duration) {
        val json = objectMapper.writeValueAsString(result)
        redisTemplate.opsForValue().set("idempotency:$idempotencyKey", json, ttl)
    }
}
```

## Handling Duplicates in Consumers

### Deduplication Window

Track recent message IDs to detect duplicates.

```kotlin
@Service
class DeduplicatingConsumer(
    private val redisTemplate: RedisTemplate<String, String>
) {
    
    private val deduplicationWindow = Duration.ofHours(24)
    
    fun isDuplicate(eventId: UUID): Boolean {
        val key = "processed:$eventId"
        val wasAbsent = redisTemplate.opsForValue().setIfAbsent(
            key,
            "1",
            deduplicationWindow
        ) == false
        
        return wasAbsent // true if key already existed
    }
    
    fun processEvent(event: DomainEvent, handler: (DomainEvent) -> Unit) {
        if (isDuplicate(event.eventId)) {
            logger.info("Duplicate event ${event.eventId}, skipping")
            return
        }
        
        handler(event)
    }
}
```

## Best Practices

1. **Enable producer idempotence**: Always set `enable.idempotence=true`
2. **Use transactions for EOS**: When you need exactly-once across partitions
3. **Implement outbox pattern**: For database + Kafka atomicity
4. **Track processed events**: Use deduplication table or cache
5. **Design idempotent operations**: Make business logic naturally idempotent
6. **Use unique constraints**: Leverage database constraints
7. **Set appropriate timeouts**: Balance between reliability and latency
8. **Monitor duplicate rates**: Track how often duplicates occur
9. **Test failure scenarios**: Simulate crashes, network issues
10. **Document guarantees**: Be clear about delivery semantics

## Anti-Patterns to Avoid

1. **Assuming exactly-once without configuration**: Default is at-least-once
2. **Ignoring duplicates**: Always handle potential duplicates
3. **Non-idempotent operations**: Incrementing counters without checks
4. **No deduplication**: Not tracking processed messages
5. **Infinite deduplication window**: Use TTL for processed events
6. **Synchronous processing**: Blocking on every message
7. **No error handling**: Failing silently on duplicates

## Related Topics

- [Kafka Fundamentals](./kafka-fundamentals.md)
- [Dead Letter Queues](./dead-letter-queues.md)
- [Outbox Pattern](./outbox-pattern.md)
- [Event Sourcing](./event-sourcing.md)
