# Troubleshooting Mode-Specific Issues

## Overview

This document provides solutions for common issues encountered when running in monolith or microservices mode.

## Monolith Mode Issues

### Issue 1: Out of Memory (OOM)

**Symptom**: Application crashes with `java.lang.OutOfMemoryError`

**Cause**: All modules in single JVM consuming too much memory

**Solution**:

```bash
# Increase JVM heap size
export JAVA_OPTS="-Xmx2g -Xms1g"
./gradlew bootRun

# Or in IDE (IntelliJ):
# Run → Edit Configurations → VM options: -Xmx2g -Xms1g
```

**Prevention**:

- Monitor memory usage during development
- Use profiler to identify memory leaks
- Optimize caching strategies

### Issue 2: Slow Startup Time

**Symptom**: Application takes >30 seconds to start

**Cause**: Loading all modules and initializing all beans

**Solution**:

```bash
# Use Spring Boot DevTools for faster restart
# Add to build.gradle.kts:
developmentOnly 'org.springframework.boot:spring-boot-devtools'

# Use lazy initialization
spring:
  main:
    lazy-initialization: true
```

**Prevention**:

- Profile startup time
- Identify slow bean initialization
- Use conditional bean loading

### Issue 3: Circular Dependencies

**Symptom**: `BeanCurrentlyInCreationException` or circular dependency error

**Cause**: Module A depends on B, B depends on A

**Solution**:

```kotlin
// Before: Circular dependency
// Module A
@Service
class AService(private val bService: BService)

// Module B
@Service
class BService(private val aService: AService)

// After: Extract common code to shared module
// Shared module
@Service
class CommonService

// Module A
@Service
class AService(private val commonService: CommonService)

// Module B
@Service
class BService(private val commonService: CommonService)
```

**Prevention**:

- Use ArchUnit to detect circular dependencies
- Design modules with clear dependencies
- Use event-driven communication instead of direct calls

### Issue 4: Test Isolation Problems

**Symptom**: Tests pass individually but fail when run together

**Cause**: Shared state between tests

**Solution**:

```kotlin
// Good: Clean state between tests
@SpringBootTest
class UserServiceTest {
    
    @Autowired
    private lateinit var userRepository: UserRepository
    
    @BeforeEach
    fun setup() {
        userRepository.deleteAll()  // Clean state
    }
    
    @Test
    fun testCreateUser() {
        // Test code
    }
}

// Bad: Shared state
@SpringBootTest
class UserServiceTest {
    
    @Autowired
    private lateinit var userRepository: UserRepository
    
    @Test
    fun testCreateUser() {
        // Test code - may fail if previous test left data
    }
}
```

**Prevention**:

- Use `@DirtiesContext` to reset context between tests
- Clean up test data in `@AfterEach`
- Use Testcontainers for isolated databases

### Issue 5: Event Listener Not Called

**Symptom**: Event published but listener not invoked

**Cause**: Listener not registered or async processing issue

**Solution**:

```kotlin
// Check 1: Listener is registered
@Service
class MyListener {
    @EventListener
    fun onEvent(event: MyEvent) {
        logger.info("Event received")
    }
}

// Check 2: Event is published
@Service
class MyService(
    private val applicationEventPublisher: ApplicationEventPublisher
) {
    fun doSomething() {
        applicationEventPublisher.publishEvent(MyEvent())
    }
}

// Check 3: Async listeners need time
@Test
fun testAsyncListener() {
    service.doSomething()
    
    // Wait for async processing
    Thread.sleep(1000)
    
    // Verify listener was called
    verify(listener).onEvent(any())
}

// Check 4: Enable async processing
@Configuration
@EnableAsync
class AsyncConfiguration
```

**Prevention**:

- Add logging to verify event publication
- Add logging to verify listener invocation
- Use `@Async` for long-running listeners
- Test async behavior with proper waits

## Microservices Mode Issues

### Issue 1: Service Not Starting

**Symptom**: Service fails to start or crashes immediately

**Cause**: Configuration error, missing dependencies, or port conflict

**Solution**:

```bash
# Check logs
docker-compose logs service-name

# Check port availability
lsof -i :8080

# Verify configuration
docker-compose config

# Restart service
docker-compose restart service-name
```

**Prevention**:

- Validate configuration on startup
- Use health checks
- Monitor service logs

### Issue 2: Kafka Connection Issues

**Symptom**: `KafkaException` or connection timeout

**Cause**: Kafka broker not running or misconfigured

**Solution**:

```bash
# Check Kafka is running
docker-compose ps kafka

# Check Kafka logs
docker-compose logs kafka

# Verify bootstrap servers
echo $KAFKA_BROKERS

# Test connection
docker-compose exec kafka kafka-broker-api-versions.sh \
  --bootstrap-server kafka:9092
```

**Prevention**:

- Use health checks for Kafka
- Validate bootstrap servers on startup
- Monitor Kafka broker health

### Issue 3: Database Connection Pool Exhausted

**Symptom**: `HikariPool - Connection is not available` error

**Cause**: Too many connections or connection leaks

**Solution**:

```yaml
# Increase connection pool size
spring:
  datasource:
    hikari:
      maximum-pool-size: 50
      minimum-idle: 10
      connection-timeout: 30000
      idle-timeout: 600000
      max-lifetime: 1800000

# Monitor connection usage
management:
  endpoints:
    web:
      exposure:
        include: health,metrics
```

**Prevention**:

- Monitor connection pool metrics
- Set appropriate pool size
- Close connections properly
- Use connection pooling best practices

### Issue 4: Message Processing Lag

**Symptom**: Kafka consumer lag increasing

**Cause**: Slow message processing or insufficient consumers

**Solution**:

```kotlin
// Increase concurrency
@Configuration
class KafkaConfiguration {
    @Bean
    fun kafkaListenerContainerFactory(
        consumerFactory: ConsumerFactory<String, Event>
    ): ConcurrentKafkaListenerContainerFactory<String, Event> {
        val factory = ConcurrentKafkaListenerContainerFactory<String, Event>()
        factory.consumerFactory = consumerFactory
        factory.setConcurrency(10)  // Increase parallelism
        return factory
    }
}

// Optimize message processing
@Service
class EventListener {
    @KafkaListener(topics = ["events"])
    fun onEvent(event: Event) {
        // Optimize processing
        // Use batch processing if possible
        // Avoid blocking operations
    }
}
```

**Prevention**:

- Monitor consumer lag
- Optimize message processing
- Scale consumers as needed
- Use batch processing

### Issue 5: Service-to-Service Communication Failures

**Symptom**: `RestClientException` or timeout errors

**Cause**: Service unavailable, network issues, or timeout too short

**Solution**:

```kotlin
// Add retry logic
@Service
class ResilientClient(
    private val restTemplate: RestTemplate
) {
    fun callService(url: String): String {
        val retryTemplate = RetryTemplate()
        retryTemplate.setRetryPolicy(
            SimpleRetryPolicy(3)  // Retry 3 times
        )
        retryTemplate.setBackOffPolicy(
            ExponentialBackOffPolicy()
        )
        
        return retryTemplate.execute<String> {
            restTemplate.getForObject(url, String::class.java)
        }
    }
}

// Add circuit breaker
@Service
class CircuitBreakerClient(
    private val restTemplate: RestTemplate
) {
    @CircuitBreaker(
        name = "serviceCall",
        fallbackMethod = "fallback"
    )
    fun callService(url: String): String {
        return restTemplate.getForObject(url, String::class.java)!!
    }
    
    fun fallback(url: String, ex: Exception): String {
        logger.error("Service call failed, using fallback", ex)
        return "{}"
    }
}

// Increase timeout
spring:
  cloud:
    openfeign:
      client:
        config:
          default:
            connectTimeout: 5000
            readTimeout: 10000
```

**Prevention**:

- Implement circuit breakers
- Add retry logic
- Set appropriate timeouts
- Monitor service health

### Issue 6: Data Consistency Issues

**Symptom**: Data inconsistency between services

**Cause**: Eventual consistency or failed message processing

**Solution**:

```kotlin
// Implement idempotent processing
@Service
class EventListener {
    @KafkaListener(topics = ["events"])
    fun onEvent(event: Event) {
        // Check if already processed
        if (repository.exists(event.id)) {
            logger.info("Event already processed: ${event.id}")
            return
        }
        
        // Process event
        processEvent(event)
        
        // Mark as processed
        repository.save(ProcessedEvent(event.id))
    }
}

// Implement saga pattern for distributed transactions
@Service
class OrderSaga {
    fun createOrder(order: Order) {
        try {
            // Step 1: Create order
            val createdOrder = orderService.create(order)
            
            // Step 2: Reserve inventory
            inventoryService.reserve(createdOrder.items)
            
            // Step 3: Process payment
            paymentService.process(createdOrder.payment)
            
            // Step 4: Confirm order
            orderService.confirm(createdOrder.id)
        } catch (e: Exception) {
            // Compensate on failure
            compensate(order)
        }
    }
    
    private fun compensate(order: Order) {
        // Undo changes
        inventoryService.release(order.items)
        paymentService.refund(order.payment)
        orderService.cancel(order.id)
    }
}
```

**Prevention**:

- Design for eventual consistency
- Implement idempotent operations
- Use saga pattern for distributed transactions
- Monitor data consistency

## Common Issues in Both Modes

### Issue 1: High Memory Usage

**Symptom**: Application consuming excessive memory

**Cause**: Memory leaks, inefficient caching, or large data structures

**Solution**:

```bash
# Profile memory usage
jmap -heap <pid>
jmap -histo <pid>

# Use profiler
./gradlew bootRun --args='--debug'

# Monitor with JConsole
jconsole
```

**Prevention**:

- Monitor memory metrics
- Use profiler regularly
- Implement proper caching strategies
- Clean up resources

### Issue 2: High CPU Usage

**Symptom**: Application consuming excessive CPU

**Cause**: Busy loops, inefficient algorithms, or excessive logging

**Solution**:

```bash
# Profile CPU usage
jstack <pid>

# Identify hot spots
./gradlew bootRun --args='--debug'

# Reduce logging
logging:
  level:
    root: WARN
```

**Prevention**:

- Monitor CPU metrics
- Profile regularly
- Optimize algorithms
- Reduce logging verbosity

### Issue 3: Slow Response Times

**Symptom**: API responses taking >1 second

**Cause**: Database queries, external API calls, or inefficient code

**Solution**:

```kotlin
// Add timing logs
@Component
class TimingInterceptor : HandlerInterceptor {
    override fun preHandle(
        request: HttpServletRequest,
        response: HttpServletResponse,
        handler: Any
    ): Boolean {
        request.setAttribute("startTime", System.currentTimeMillis())
        return true
    }
    
    override fun afterCompletion(
        request: HttpServletRequest,
        response: HttpServletResponse,
        handler: Any,
        ex: Exception?
    ) {
        val startTime = request.getAttribute("startTime") as Long
        val duration = System.currentTimeMillis() - startTime
        logger.info("${request.requestURI} took ${duration}ms")
    }
}

// Use caching
@Service
class UserService(
    private val userRepository: UserRepository,
    private val cacheManager: CacheManager
) {
    @Cacheable("users")
    fun getUser(id: Long): User {
        return userRepository.findById(id)
    }
}
```

**Prevention**:

- Monitor response times
- Profile slow endpoints
- Implement caching
- Optimize database queries

## Debugging Tips

### Enable Debug Logging

```yaml
logging:
  level:
    root: DEBUG
    org.springframework: DEBUG
    org.hibernate.SQL: DEBUG
    org.hibernate.type.descriptor.sql.BasicBinder: TRACE
```

### Use Spring Boot Actuator

```yaml
management:
  endpoints:
    web:
      exposure:
        include: health,metrics,env,configprops
```

### Monitor with Micrometer

```kotlin
@Service
class MonitoredService(
    private val meterRegistry: MeterRegistry
) {
    fun processEvent(event: Event) {
        val timer = Timer.start(meterRegistry)
        try {
            // Process event
        } finally {
            timer.stop(Timer.builder("event.processing")
                .tag("type", event.type)
                .register(meterRegistry))
        }
    }
}
```

## Key Takeaways

1. **Monitor metrics** - CPU, memory, response times
2. **Enable logging** - Debug issues quickly
3. **Use profilers** - Identify bottlenecks
4. **Implement resilience** - Retries, circuit breakers
5. **Test thoroughly** - Both modes
6. **Document issues** - Share solutions
7. **Automate health checks** - Catch issues early

## Related Documentation

- [When to Use Each Mode](when-to-use-each-mode.md)
- [Monolith Mode Testing](monolith-mode-testing.md)
- [Microservices Mode Testing](microservices-mode-testing.md)
- [Configuration Profiles](configuration-profiles.md)
