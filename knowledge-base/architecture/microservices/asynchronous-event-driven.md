# Asynchronous Event-Driven Communication

## Overview

Asynchronous event-driven communication decouples microservices by using events as the primary communication mechanism. Services publish events when something happens, and other services subscribe to events they care about.

## When to Use

- Decoupling services (loose coupling)
- Long-running operations
- Broadcasting information to multiple services
- Event sourcing and audit trails
- Handling eventual consistency
- High-throughput scenarios

## When NOT to Use

- Real-time request-response needed immediately
- Simple CRUD operations (use REST)
- Synchronous workflows requiring immediate feedback
- Operations requiring strong consistency

## Architecture Patterns

### 1. Event Notification Pattern

Services publish events when state changes occur:

```kotlin
// Event definition
data class UserCreatedEvent(
    val userId: String,
    val email: String,
    val name: String,
    val timestamp: Instant = Instant.now()
) : DomainEvent

// Publisher
@Service
class UserService(
    private val eventPublisher: EventPublisher
) {
    fun createUser(email: String, name: String): User {
        val user = User(email = email, name = name)
        userRepository.save(user)
        
        // Publish event
        eventPublisher.publish(UserCreatedEvent(
            userId = user.id,
            email = user.email,
            name = user.name
        ))
        
        return user
    }
}

// Subscriber
@Service
class EmailNotificationService(
    private val emailService: EmailService
) {
    @EventListener
    fun onUserCreated(event: UserCreatedEvent) {
        emailService.sendWelcomeEmail(event.email, event.name)
    }
}
```

### 2. Event Sourcing Pattern

Store all state changes as immutable events:

```kotlin
// Event store
@Service
class EventStore(
    private val eventRepository: EventRepository
) {
    fun append(aggregateId: String, event: DomainEvent) {
        val storedEvent = StoredEvent(
            aggregateId = aggregateId,
            eventType = event::class.simpleName!!,
            payload = objectMapper.writeValueAsString(event),
            timestamp = Instant.now()
        )
        eventRepository.save(storedEvent)
    }
    
    fun getEvents(aggregateId: String): List<DomainEvent> {
        return eventRepository.findByAggregateId(aggregateId)
            .map { deserializeEvent(it) }
    }
}

// Aggregate reconstruction
@Service
class OrderAggregateService(
    private val eventStore: EventStore
) {
    fun getOrder(orderId: String): Order {
        val events = eventStore.getEvents(orderId)
        return Order.fromEvents(events)
    }
}
```

### 3. CQRS Pattern (Command Query Responsibility Segregation)

Separate read and write models:

```kotlin
// Command side (write)
@Service
class OrderCommandService(
    private val eventPublisher: EventPublisher,
    private val eventStore: EventStore
) {
    fun createOrder(command: CreateOrderCommand): String {
        val orderId = UUID.randomUUID().toString()
        
        val event = OrderCreatedEvent(
            orderId = orderId,
            customerId = command.customerId,
            items = command.items,
            totalAmount = command.totalAmount
        )
        
        eventStore.append(orderId, event)
        eventPublisher.publish(event)
        
        return orderId
    }
}

// Query side (read)
@Service
class OrderQueryService(
    private val orderReadRepository: OrderReadRepository
) {
    fun getOrder(orderId: String): OrderReadModel {
        return orderReadRepository.findById(orderId)
            ?: throw OrderNotFoundException(orderId)
    }
    
    fun getOrdersByCustomer(customerId: String): List<OrderReadModel> {
        return orderReadRepository.findByCustomerId(customerId)
    }
}

// Projection (updates read model from events)
@Service
class OrderProjection(
    private val orderReadRepository: OrderReadRepository
) {
    @EventListener
    fun onOrderCreated(event: OrderCreatedEvent) {
        val readModel = OrderReadModel(
            id = event.orderId,
            customerId = event.customerId,
            items = event.items,
            totalAmount = event.totalAmount,
            status = "CREATED",
            createdAt = event.timestamp
        )
        orderReadRepository.save(readModel)
    }
    
    @EventListener
    fun onOrderShipped(event: OrderShippedEvent) {
        orderReadRepository.findById(event.orderId)?.let {
            it.status = "SHIPPED"
            it.shippedAt = event.timestamp
            orderReadRepository.save(it)
        }
    }
}
```

## Kafka Integration

### Producer Configuration

```kotlin
@Configuration
class KafkaProducerConfig {
    @Bean
    fun producerFactory(): ProducerFactory<String, String> {
        val configProps = mapOf(
            ProducerConfig.BOOTSTRAP_SERVERS_CONFIG to "localhost:9092",
            ProducerConfig.KEY_SERIALIZER_CLASS_CONFIG to StringSerializer::class.java,
            ProducerConfig.VALUE_SERIALIZER_CLASS_CONFIG to StringSerializer::class.java,
            ProducerConfig.ACKS_CONFIG to "all",
            ProducerConfig.RETRIES_CONFIG to 3,
            ProducerConfig.ENABLE_IDEMPOTENCE_CONFIG to true
        )
        return DefaultKafkaProducerFactory(configProps)
    }
    
    @Bean
    fun kafkaTemplate(): KafkaTemplate<String, String> {
        return KafkaTemplate(producerFactory())
    }
}

@Service
class EventPublisher(
    private val kafkaTemplate: KafkaTemplate<String, String>,
    private val objectMapper: ObjectMapper
) {
    fun publish(event: DomainEvent) {
        val topic = event::class.simpleName!!.toKebabCase()
        val payload = objectMapper.writeValueAsString(event)
        
        kafkaTemplate.send(topic, event.aggregateId, payload)
            .addCallback(
                { result ->
                    logger.info("Published event to topic: $topic")
                },
                { ex ->
                    logger.error("Failed to publish event", ex)
                }
            )
    }
}
```

### Consumer Configuration

```kotlin
@Configuration
class KafkaConsumerConfig {
    @Bean
    fun consumerFactory(): ConsumerFactory<String, String> {
        val configProps = mapOf(
            ConsumerConfig.BOOTSTRAP_SERVERS_CONFIG to "localhost:9092",
            ConsumerConfig.GROUP_ID_CONFIG to "order-service",
            ConsumerConfig.KEY_DESERIALIZER_CLASS_CONFIG to StringDeserializer::class.java,
            ConsumerConfig.VALUE_DESERIALIZER_CLASS_CONFIG to StringDeserializer::class.java,
            ConsumerConfig.AUTO_OFFSET_RESET_CONFIG to "earliest",
            ConsumerConfig.ENABLE_AUTO_COMMIT_CONFIG to false
        )
        return DefaultKafkaConsumerFactory(configProps)
    }
    
    @Bean
    fun kafkaListenerContainerFactory(): ConcurrentKafkaListenerContainerFactory<String, String> {
        val factory = ConcurrentKafkaListenerContainerFactory<String, String>()
        factory.consumerFactory = consumerFactory()
        factory.setConcurrency(3)
        return factory
    }
}

@Service
class EventSubscriber(
    private val objectMapper: ObjectMapper
) {
    @KafkaListener(topics = ["user-created-event"], groupId = "notification-service")
    fun onUserCreated(message: String) {
        try {
            val event = objectMapper.readValue(message, UserCreatedEvent::class.java)
            logger.info("Received user created event: ${event.userId}")
            // Handle event
        } catch (ex: Exception) {
            logger.error("Failed to process user created event", ex)
        }
    }
}
```

## Outbox Pattern

Ensure reliable event publishing with transactional outbox:

```kotlin
// Outbox table
@Entity
@Table(name = "outbox_events")
data class OutboxEvent(
    @Id
    val id: String = UUID.randomUUID().toString(),
    val aggregateId: String,
    val eventType: String,
    val payload: String,
    val published: Boolean = false,
    val createdAt: Instant = Instant.now(),
    val publishedAt: Instant? = null
)

// Service with transactional outbox
@Service
@Transactional
class OrderServiceWithOutbox(
    private val orderRepository: OrderRepository,
    private val outboxRepository: OutboxRepository
) {
    fun createOrder(command: CreateOrderCommand): String {
        val orderId = UUID.randomUUID().toString()
        val order = Order(id = orderId, customerId = command.customerId)
        
        // Save order and outbox event in same transaction
        orderRepository.save(order)
        
        val outboxEvent = OutboxEvent(
            aggregateId = orderId,
            eventType = "OrderCreatedEvent",
            payload = objectMapper.writeValueAsString(
                OrderCreatedEvent(orderId, command.customerId)
            )
        )
        outboxRepository.save(outboxEvent)
        
        return orderId
    }
}

// Outbox publisher (runs periodically)
@Service
class OutboxPublisher(
    private val outboxRepository: OutboxRepository,
    private val kafkaTemplate: KafkaTemplate<String, String>
) {
    @Scheduled(fixedDelay = 1000)
    fun publishPendingEvents() {
        val pendingEvents = outboxRepository.findByPublishedFalse()
        
        for (event in pendingEvents) {
            try {
                kafkaTemplate.send(event.eventType.toKebabCase(), event.aggregateId, event.payload)
                    .get() // Wait for send to complete
                
                event.published = true
                event.publishedAt = Instant.now()
                outboxRepository.save(event)
            } catch (ex: Exception) {
                logger.error("Failed to publish outbox event: ${event.id}", ex)
            }
        }
    }
}
```

## Dead Letter Queue (DLQ) Handling

```kotlin
@Service
class EventErrorHandler(
    private val kafkaTemplate: KafkaTemplate<String, String>
) {
    @KafkaListener(topics = ["user-created-event"], groupId = "order-service")
    fun onUserCreated(message: String, @Header(KafkaHeaders.RECEIVED_TOPIC) topic: String) {
        try {
            val event = objectMapper.readValue(message, UserCreatedEvent::class.java)
            processEvent(event)
        } catch (ex: Exception) {
            logger.error("Failed to process event from $topic", ex)
            sendToDLQ(topic, message, ex)
        }
    }
    
    private fun sendToDLQ(originalTopic: String, message: String, ex: Exception) {
        val dlqTopic = "$originalTopic.dlq"
        kafkaTemplate.send(dlqTopic, message)
            .addCallback(
                { logger.info("Sent message to DLQ: $dlqTopic") },
                { error -> logger.error("Failed to send to DLQ", error) }
            )
    }
}
```

## Idempotency

Ensure events are processed exactly once:

```kotlin
@Service
class IdempotentEventProcessor(
    private val processedEventRepository: ProcessedEventRepository
) {
    fun processEvent(event: DomainEvent): Boolean {
        val eventId = event.eventId
        
        // Check if already processed
        if (processedEventRepository.existsById(eventId)) {
            logger.info("Event already processed: $eventId")
            return false
        }
        
        try {
            // Process event
            handleEvent(event)
            
            // Mark as processed
            processedEventRepository.save(ProcessedEvent(id = eventId, processedAt = Instant.now()))
            return true
        } catch (ex: Exception) {
            logger.error("Failed to process event: $eventId", ex)
            throw ex
        }
    }
}
```

## Monitoring

### Key Metrics

- Event publish latency
- Event processing latency
- Consumer lag
- Failed event count
- DLQ message count

### Example Monitoring

```kotlin
@Component
class EventMetrics(
    private val meterRegistry: MeterRegistry
) {
    fun recordEventPublished(eventType: String, duration: Long) {
        Timer.builder("event.published")
            .tag("type", eventType)
            .publishPercentiles(0.5, 0.95, 0.99)
            .register(meterRegistry)
            .record(duration, TimeUnit.MILLISECONDS)
    }
    
    fun recordEventProcessed(eventType: String, duration: Long) {
        Timer.builder("event.processed")
            .tag("type", eventType)
            .publishPercentiles(0.5, 0.95, 0.99)
            .register(meterRegistry)
            .record(duration, TimeUnit.MILLISECONDS)
    }
    
    fun recordEventError(eventType: String) {
        Counter.builder("event.errors")
            .tag("type", eventType)
            .register(meterRegistry)
            .increment()
    }
}
```

## Common Pitfalls

1. **No Idempotency**: Events may be processed multiple times
2. **Lost Events**: No persistence for failed publishes
3. **No DLQ**: Failed events disappear without trace
4. **Tight Coupling**: Subscribers tightly coupled to event structure
5. **No Versioning**: Can't evolve event schemas
6. **Missing Correlation**: Can't trace events across services
7. **No Monitoring**: Can't detect processing delays

## Related Patterns

- [Event Sourcing](../event-sourcing/)
- [Kafka Architecture](../../messaging/kafka/)
- [Distributed Tracing](./distributed-tracing-correlation.md)
- [Service-to-Service Authentication](./service-to-service-auth.md)
