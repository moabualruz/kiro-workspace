# Communication Patterns: Spring Events vs Kafka

## Overview

The modular monolith supports two communication patterns: Spring Events for monolith mode and Kafka for microservices mode. This document covers both patterns and how to implement them.

## Communication Pattern Comparison

| Aspect | Spring Events | Kafka |
|--------|---------------|-------|
| **Mode** | Monolith | Microservices |
| **Latency** | <1ms | 10-50ms |
| **Delivery** | Synchronous | Asynchronous |
| **Persistence** | In-memory | Persistent |
| **Scalability** | Single JVM | Distributed |
| **Ordering** | Per-thread | Per-partition |
| **Replay** | Not supported | Supported |
| **Complexity** | Low | High |

## Spring Events (Monolith Mode)

### What are Spring Events?

Spring Events provide in-process, synchronous event publishing and listening within a single JVM.

### Publishing Events

```kotlin
// Define event
class UserCreatedEvent(
    val userId: Long,
    val email: String,
    val timestamp: Instant = Instant.now()
) : ApplicationEvent(this)

// Publish event
@Service
class UserService(
    private val userRepository: UserRepository,
    private val applicationEventPublisher: ApplicationEventPublisher
) {
    fun createUser(request: CreateUserRequest): User {
        // Create user
        val user = User(
            email = request.email,
            name = request.name
        )
        val saved = userRepository.save(user)
        
        // Publish event
        applicationEventPublisher.publishEvent(
            UserCreatedEvent(
                userId = saved.id,
                email = saved.email
            )
        )
        
        return saved
    }
}
```

### Listening to Events

```kotlin
// Method 1: @EventListener annotation
@Service
class AuditService {
    @EventListener
    fun onUserCreated(event: UserCreatedEvent) {
        logger.info("User created: ${event.email}")
        // Log audit event
    }
}

// Method 2: ApplicationListener interface
@Service
class NotificationService : ApplicationListener<UserCreatedEvent> {
    override fun onApplicationEvent(event: UserCreatedEvent) {
        logger.info("Sending welcome email to ${event.email}")
        // Send email
    }
}

// Method 3: Conditional listeners
@Service
class AnalyticsService {
    @EventListener(condition = "#event.email.endsWith('@company.com')")
    fun onCompanyUserCreated(event: UserCreatedEvent) {
        logger.info("Company user created: ${event.email}")
    }
}
```

### Async Event Handling

```kotlin
// Enable async event handling
@Configuration
@EnableAsync
class AsyncConfiguration

// Async listener
@Service
class EmailService {
    @EventListener
    @Async
    fun onUserCreated(event: UserCreatedEvent) {
        // This runs in a separate thread
        Thread.sleep(1000)  // Simulate email sending
        logger.info("Email sent to ${event.email}")
    }
}

// Test async event
@Test
fun testAsyncEventHandling() {
    val user = userService.createUser(createUserRequest)
    
    // Wait for async processing
    Thread.sleep(2000)
    
    // Verify email was sent
    verify(emailService).sendWelcomeEmail(user.email)
}
```

### Event Ordering

```kotlin
// Control event listener order
@Service
class FirstListener {
    @EventListener
    @Order(1)
    fun onUserCreated(event: UserCreatedEvent) {
        logger.info("First listener")
    }
}

@Service
class SecondListener {
    @EventListener
    @Order(2)
    fun onUserCreated(event: UserCreatedEvent) {
        logger.info("Second listener")
    }
}

// Output:
// First listener
// Second listener
```

### Error Handling

```kotlin
@Service
class RobustEventListener {
    @EventListener
    fun onUserCreated(event: UserCreatedEvent) {
        try {
            // Process event
            processEvent(event)
        } catch (e: Exception) {
            logger.error("Error processing event", e)
            // Handle error gracefully
            // Don't propagate exception
        }
    }
}
```

## Kafka (Microservices Mode)

### What is Kafka?

Kafka is a distributed event streaming platform that provides persistent, asynchronous message publishing and consumption.

### Publishing Events

```kotlin
// Define event
data class UserCreatedEvent(
    val userId: Long,
    val email: String,
    val timestamp: Instant = Instant.now()
)

// Publish event
@Service
class UserService(
    private val userRepository: UserRepository,
    private val kafkaTemplate: KafkaTemplate<String, UserCreatedEvent>
) {
    fun createUser(request: CreateUserRequest): User {
        // Create user
        val user = User(
            email = request.email,
            name = request.name
        )
        val saved = userRepository.save(user)
        
        // Publish event to Kafka
        kafkaTemplate.send(
            "user-events",
            saved.id.toString(),  // Key
            UserCreatedEvent(
                userId = saved.id,
                email = saved.email
            )
        )
        
        return saved
    }
}
```

### Listening to Events

```kotlin
// Kafka listener
@Service
class AuditService {
    @KafkaListener(topics = ["user-events"], groupId = "audit-service")
    fun onUserCreated(event: UserCreatedEvent) {
        logger.info("User created: ${event.email}")
        // Log audit event
    }
}

// Multiple listeners
@Service
class NotificationService {
    @KafkaListener(topics = ["user-events"], groupId = "notification-service")
    fun onUserCreated(event: UserCreatedEvent) {
        logger.info("Sending welcome email to ${event.email}")
        // Send email
    }
}
```

### Error Handling and Retries

```kotlin
@Service
class RobustKafkaListener {
    @KafkaListener(topics = ["user-events"], groupId = "audit-service")
    fun onUserCreated(
        event: UserCreatedEvent,
        @Header(KafkaHeaders.RECEIVED_TOPIC) topic: String,
        @Header(KafkaHeaders.RECEIVED_PARTITION_ID) partition: Int,
        @Header(KafkaHeaders.OFFSET) offset: Long
    ) {
        try {
            logger.info("Processing event from $topic:$partition:$offset")
            processEvent(event)
        } catch (e: Exception) {
            logger.error("Error processing event, will retry", e)
            // Kafka will retry based on configuration
            throw e
        }
    }
}

// Configuration
@Configuration
class KafkaConfiguration {
    @Bean
    fun kafkaListenerContainerFactory(
        consumerFactory: ConsumerFactory<String, UserCreatedEvent>
    ): ConcurrentKafkaListenerContainerFactory<String, UserCreatedEvent> {
        val factory = ConcurrentKafkaListenerContainerFactory<String, UserCreatedEvent>()
        factory.consumerFactory = consumerFactory
        factory.setConcurrency(3)  // Parallel processing
        
        // Error handling
        factory.setCommonErrorHandler(
            DefaultErrorHandler(
                FixedBackOff(1000, 3)  // Retry 3 times with 1 second delay
            )
        )
        
        return factory
    }
}
```

### Dead Letter Queue (DLQ)

```kotlin
@Configuration
class KafkaErrorHandlingConfiguration {
    
    @Bean
    fun kafkaListenerContainerFactory(
        consumerFactory: ConsumerFactory<String, UserCreatedEvent>
    ): ConcurrentKafkaListenerContainerFactory<String, UserCreatedEvent> {
        val factory = ConcurrentKafkaListenerContainerFactory<String, UserCreatedEvent>()
        factory.consumerFactory = consumerFactory
        
        // Send failed messages to DLQ
        val errorHandler = DefaultErrorHandler(
            DeadLetterPublishingRecoverer(kafkaTemplate())
        )
        factory.setCommonErrorHandler(errorHandler)
        
        return factory
    }
    
    @Bean
    fun kafkaTemplate(producerFactory: ProducerFactory<String, UserCreatedEvent>): 
        KafkaTemplate<String, UserCreatedEvent> {
        return KafkaTemplate(producerFactory)
    }
}

// Listen to DLQ
@Service
class DLQListener {
    @KafkaListener(topics = ["user-events.DLT"])
    fun handleDLQ(
        event: UserCreatedEvent,
        @Header(KafkaHeaders.EXCEPTION_MESSAGE) exceptionMessage: String
    ) {
        logger.error("Message in DLQ: $exceptionMessage")
        // Alert operations team
    }
}
```

## Unified Communication Pattern

### Abstraction Layer

Create an abstraction layer to support both Spring Events and Kafka:

```kotlin
// Define event interface
interface DomainEvent {
    val aggregateId: Long
    val timestamp: Instant
}

// Define publisher interface
interface EventPublisher {
    fun publish(event: DomainEvent)
}

// Spring Events implementation
@Service
class SpringEventPublisher(
    private val applicationEventPublisher: ApplicationEventPublisher
) : EventPublisher {
    override fun publish(event: DomainEvent) {
        applicationEventPublisher.publishEvent(event)
    }
}

// Kafka implementation
@Service
class KafkaEventPublisher(
    private val kafkaTemplate: KafkaTemplate<String, DomainEvent>
) : EventPublisher {
    override fun publish(event: DomainEvent) {
        kafkaTemplate.send(
            "domain-events",
            event.aggregateId.toString(),
            event
        )
    }
}

// Use abstraction
@Service
class UserService(
    private val userRepository: UserRepository,
    private val eventPublisher: EventPublisher
) {
    fun createUser(request: CreateUserRequest): User {
        val user = User(email = request.email, name = request.name)
        val saved = userRepository.save(user)
        
        // Works with both Spring Events and Kafka
        eventPublisher.publish(
            UserCreatedEvent(userId = saved.id, email = saved.email)
        )
        
        return saved
    }
}
```

### Configuration-Based Selection

```yaml
# application-local.yml (Monolith mode)
app:
  event-publisher: spring-events

# application-prod.yml (Microservices mode)
app:
  event-publisher: kafka
```

```kotlin
@Configuration
class EventPublisherConfiguration {
    
    @Bean
    @ConditionalOnProperty(name = "app.event-publisher", havingValue = "spring-events")
    fun springEventPublisher(
        applicationEventPublisher: ApplicationEventPublisher
    ): EventPublisher {
        return SpringEventPublisher(applicationEventPublisher)
    }
    
    @Bean
    @ConditionalOnProperty(name = "app.event-publisher", havingValue = "kafka")
    fun kafkaEventPublisher(
        kafkaTemplate: KafkaTemplate<String, DomainEvent>
    ): EventPublisher {
        return KafkaEventPublisher(kafkaTemplate)
    }
}
```

## Testing Both Patterns

### Testing Spring Events

```kotlin
@SpringBootTest
class UserServiceSpringEventsTest {
    
    @Autowired
    private lateinit var userService: UserService
    
    @MockBean
    private lateinit var auditService: AuditService
    
    @Test
    fun testUserCreationPublishesEvent() {
        // Act
        userService.createUser(createUserRequest)
        
        // Assert - Verify listener was called
        verify(auditService).onUserCreated(any())
    }
}
```

### Testing Kafka

```kotlin
@SpringBootTest
@Testcontainers
class UserServiceKafkaTest {
    
    @Container
    static KafkaContainer kafka = 
        KafkaContainer(DockerImageName.parse("confluentinc/cp-kafka:7.5.0"))
    
    @Autowired
    private lateinit var userService: UserService
    
    @Autowired
    private lateinit var kafkaTemplate: KafkaTemplate<String, UserCreatedEvent>
    
    @Test
    fun testUserCreationPublishesKafkaEvent() {
        // Arrange
        val latch = CountDownLatch(1)
        var receivedEvent: UserCreatedEvent? = null
        
        @KafkaListener(topics = ["user-events"])
        fun onEvent(event: UserCreatedEvent) {
            receivedEvent = event
            latch.countDown()
        }
        
        // Act
        userService.createUser(createUserRequest)
        
        // Assert
        assertTrue(latch.await(5, TimeUnit.SECONDS))
        assertNotNull(receivedEvent)
    }
}
```

## Best Practices

### 1. Use Consistent Event Names

```kotlin
// Good: Clear, consistent naming
UserCreatedEvent
UserUpdatedEvent
UserDeletedEvent

// Bad: Inconsistent naming
UserCreated
UserModified
UserRemoved
```

### 2. Include Necessary Context

```kotlin
// Good: Include all necessary context
data class UserCreatedEvent(
    val userId: Long,
    val email: String,
    val name: String,
    val timestamp: Instant
)

// Bad: Missing context
data class UserCreatedEvent(
    val userId: Long
)
```

### 3. Handle Errors Gracefully

```kotlin
// Good: Handle errors
@EventListener
fun onUserCreated(event: UserCreatedEvent) {
    try {
        processEvent(event)
    } catch (e: Exception) {
        logger.error("Error processing event", e)
    }
}

// Bad: Let errors propagate
@EventListener
fun onUserCreated(event: UserCreatedEvent) {
    processEvent(event)  // May throw exception
}
```

### 4. Use Idempotent Listeners

```kotlin
// Good: Idempotent (safe to process multiple times)
@EventListener
fun onUserCreated(event: UserCreatedEvent) {
    val existing = auditRepository.findByEventId(event.id)
    if (existing != null) {
        return  // Already processed
    }
    
    auditRepository.save(AuditLog(eventId = event.id, ...))
}

// Bad: Not idempotent (may create duplicates)
@EventListener
fun onUserCreated(event: UserCreatedEvent) {
    auditRepository.save(AuditLog(...))
}
```

### 5. Document Event Contracts

```kotlin
/**
 * Published when a user is created.
 * 
 * Topic: user-events
 * Key: userId
 * 
 * Listeners:
 * - AuditService: Logs audit event
 * - NotificationService: Sends welcome email
 * - AnalyticsService: Tracks user creation
 */
data class UserCreatedEvent(
    val userId: Long,
    val email: String,
    val timestamp: Instant
)
```

## Key Takeaways

1. **Spring Events for monolith mode** - Fast, simple, in-process
2. **Kafka for microservices mode** - Distributed, persistent, scalable
3. **Use abstraction layer** - Support both patterns with same code
4. **Handle errors gracefully** - Implement retries and DLQ
5. **Make listeners idempotent** - Safe to process multiple times
6. **Document contracts** - Clear event schemas and listeners
7. **Test both patterns** - Ensure compatibility

## Related Documentation

- [When to Use Each Mode](when-to-use-each-mode.md)
- [Module Boundary Enforcement](module-boundary-enforcement.md)
- [Monolith Mode Testing](monolith-mode-testing.md)
- [Microservices Mode Testing](microservices-mode-testing.md)
- [Kafka Event-Driven Architecture](../../messaging/kafka/)
