# Circuit Breakers, Retries, and Bulkheads

## Overview

Resilience patterns protect microservices from cascading failures. Circuit breakers prevent requests to failing services, retries handle transient failures, and bulkheads limit resource consumption.

## Circuit Breaker Pattern

### States

1. **CLOSED**: Normal operation, requests pass through
2. **OPEN**: Service failing, requests rejected immediately
3. **HALF_OPEN**: Testing if service recovered, limited requests allowed

### Configuration

```kotlin
@Configuration
class CircuitBreakerConfig {
    @Bean
    fun circuitBreakerRegistry(): CircuitBreakerRegistry {
        val config = CircuitBreakerConfig.custom()
            .failureRateThreshold(50f)              // Open after 50% failures
            .slowCallRateThreshold(50f)             // Open after 50% slow calls
            .slowCallDurationThreshold(Duration.ofSeconds(2))
            .waitDurationInOpenState(Duration.ofSeconds(30))
            .permittedNumberOfCallsInHalfOpenState(3)
            .automaticTransitionFromOpenToHalfOpenEnabled(true)
            .recordExceptions(
                HttpClientErrorException::class.java,
                TimeoutException::class.java,
                ConnectException::class.java
            )
            .ignoreExceptions(
                ValidationException::class.java,
                NotFoundException::class.java
            )
            .build()
        
        return CircuitBreakerRegistry.of(config)
    }
}
```

### Implementation

```kotlin
@Service
class UserServiceClient(
    private val restTemplate: RestTemplate
) {
    @CircuitBreaker(
        name = "userService",
        fallbackMethod = "getUserFallback"
    )
    fun getUser(id: String): UserDto {
        logger.info("Fetching user: $id")
        
        return restTemplate.getForObject(
            "http://user-service/api/v1/users/$id",
            UserDto::class.java
        ) ?: throw UserNotFoundException(id)
    }
    
    fun getUserFallback(id: String, ex: Exception): UserDto {
        logger.warn("Circuit breaker open for user service, returning fallback", ex)
        return UserDto(
            id = id,
            name = "Fallback User",
            email = "fallback@example.com",
            cached = true
        )
    }
}
```

### Monitoring Circuit Breaker

```kotlin
@Component
class CircuitBreakerMetrics(
    private val meterRegistry: MeterRegistry,
    private val circuitBreakerRegistry: CircuitBreakerRegistry
) {
    @PostConstruct
    fun registerMetrics() {
        circuitBreakerRegistry.circuitBreakers.forEach { cb ->
            Gauge.builder("circuitbreaker.state") { cb.state.ordinal.toDouble() }
                .tag("name", cb.name)
                .register(meterRegistry)
            
            Gauge.builder("circuitbreaker.calls.total") { cb.metrics.numberOfSuccessfulCalls.toDouble() }
                .tag("name", cb.name)
                .tag("result", "success")
                .register(meterRegistry)
            
            Gauge.builder("circuitbreaker.calls.total") { cb.metrics.numberOfFailedCalls.toDouble() }
                .tag("name", cb.name)
                .tag("result", "failure")
                .register(meterRegistry)
        }
    }
}
```

## Retry Pattern

### Configuration

```kotlin
@Configuration
class RetryConfig {
    @Bean
    fun retryRegistry(): RetryRegistry {
        val config = RetryConfig.custom()
            .maxAttempts(3)
            .waitDuration(Duration.ofMillis(500))
            .intervalFunction(IntervalFunction.ofExponentialBackoff(500, 2.0))
            .retryOnException { ex ->
                ex is HttpServerErrorException ||
                ex is TimeoutException ||
                ex is ConnectException
            }
            .ignoreExceptions(
                ValidationException::class.java,
                NotFoundException::class.java
            )
            .build()
        
        return RetryRegistry.of(config)
    }
}
```

### Implementation

```kotlin
@Service
class OrderServiceClient(
    private val restTemplate: RestTemplate
) {
    @Retry(
        name = "orderService",
        fallbackMethod = "createOrderFallback"
    )
    fun createOrder(order: OrderDto): OrderDto {
        logger.info("Creating order")
        
        return restTemplate.postForObject(
            "http://order-service/api/v1/orders",
            order,
            OrderDto::class.java
        ) ?: throw OrderCreationException()
    }
    
    fun createOrderFallback(order: OrderDto, ex: Exception): OrderDto {
        logger.error("Order creation failed after retries", ex)
        throw OrderCreationException("Service temporarily unavailable")
    }
}
```

### Exponential Backoff

```kotlin
// Retry with exponential backoff
// Attempt 1: immediate
// Attempt 2: wait 500ms
// Attempt 3: wait 1000ms (500 * 2)
// Attempt 4: wait 2000ms (1000 * 2)

val config = RetryConfig.custom()
    .maxAttempts(4)
    .intervalFunction(
        IntervalFunction.ofExponentialBackoff(
            initialInterval = 500,
            multiplier = 2.0,
            randomizationFactor = 0.5  // Add randomness to prevent thundering herd
        )
    )
    .build()
```

### Jitter

```kotlin
// Add jitter to prevent thundering herd
val config = RetryConfig.custom()
    .maxAttempts(3)
    .intervalFunction(
        IntervalFunction.ofExponentialRandomBackoff(
            initialInterval = 500,
            multiplier = 2.0,
            randomizationFactor = 0.5
        )
    )
    .build()
```

## Bulkhead Pattern

### Thread Pool Bulkhead

```kotlin
@Configuration
class BulkheadConfig {
    @Bean
    fun bulkheadRegistry(): BulkheadRegistry {
        val config = BulkheadConfig.custom()
            .maxConcurrentCalls(10)
            .maxWaitDuration(Duration.ofSeconds(5))
            .build()
        
        return BulkheadRegistry.of(config)
    }
}

@Service
class PaymentServiceClient(
    private val restTemplate: RestTemplate
) {
    @Bulkhead(
        name = "paymentService",
        type = Bulkhead.Type.THREADPOOL
    )
    fun processPayment(payment: PaymentDto): PaymentDto {
        logger.info("Processing payment")
        
        return restTemplate.postForObject(
            "http://payment-service/api/v1/payments",
            payment,
            PaymentDto::class.java
        ) ?: throw PaymentProcessingException()
    }
}
```

### Semaphore Bulkhead

```kotlin
@Service
class InventoryServiceClient(
    private val restTemplate: RestTemplate
) {
    @Bulkhead(
        name = "inventoryService",
        type = Bulkhead.Type.SEMAPHORE
    )
    fun checkInventory(productId: String): InventoryDto {
        logger.info("Checking inventory for product: $productId")
        
        return restTemplate.getForObject(
            "http://inventory-service/api/v1/inventory/$productId",
            InventoryDto::class.java
        ) ?: throw InventoryException()
    }
}
```

## Combined Resilience Pattern

```kotlin
@Service
class ResilientServiceClient(
    private val restTemplate: RestTemplate
) {
    @CircuitBreaker(name = "service", fallbackMethod = "fallback")
    @Retry(name = "service")
    @Bulkhead(name = "service", type = Bulkhead.Type.THREADPOOL)
    @Timeout(name = "service")
    fun callService(request: RequestDto): ResponseDto {
        logger.info("Calling service")
        
        return restTemplate.postForObject(
            "http://service/api/v1/endpoint",
            request,
            ResponseDto::class.java
        ) ?: throw ServiceException()
    }
    
    fun fallback(request: RequestDto, ex: Exception): ResponseDto {
        logger.warn("Service unavailable, returning fallback", ex)
        return ResponseDto(cached = true)
    }
}
```

## Timeout Pattern

```kotlin
@Configuration
class TimeoutConfig {
    @Bean
    fun timedRegistry(): TimedRegistry {
        val config = TimedConfig.custom()
            .timeoutDuration(Duration.ofSeconds(5))
            .timeoutException(TimeoutException::class.java)
            .build()
        
        return TimedRegistry.of(config)
    }
}

@Service
class SlowServiceClient(
    private val restTemplate: RestTemplate
) {
    @Timeout(name = "slowService")
    fun callSlowService(): ResponseDto {
        logger.info("Calling slow service")
        
        return restTemplate.getForObject(
            "http://slow-service/api/v1/data",
            ResponseDto::class.java
        ) ?: throw ServiceException()
    }
}
```

## Rate Limiter Pattern

```kotlin
@Configuration
class RateLimiterConfig {
    @Bean
    fun rateLimiterRegistry(): RateLimiterRegistry {
        val config = RateLimiterConfig.custom()
            .limitRefreshPeriod(Duration.ofSeconds(1))
            .limitForPeriod(100)  // 100 requests per second
            .timeoutDuration(Duration.ofSeconds(5))
            .build()
        
        return RateLimiterRegistry.of(config)
    }
}

@Service
class ApiClient(
    private val restTemplate: RestTemplate
) {
    @RateLimiter(name = "api")
    fun callApi(): ResponseDto {
        logger.info("Calling API")
        
        return restTemplate.getForObject(
            "http://api/v1/data",
            ResponseDto::class.java
        ) ?: throw ApiException()
    }
}
```

## Kotlin Code Example: Complete Resilience Setup

```kotlin
@Configuration
class ResilienceConfiguration {
    @Bean
    fun circuitBreakerRegistry(): CircuitBreakerRegistry {
        val config = CircuitBreakerConfig.custom()
            .failureRateThreshold(50f)
            .slowCallRateThreshold(50f)
            .slowCallDurationThreshold(Duration.ofSeconds(2))
            .waitDurationInOpenState(Duration.ofSeconds(30))
            .permittedNumberOfCallsInHalfOpenState(3)
            .automaticTransitionFromOpenToHalfOpenEnabled(true)
            .build()
        
        return CircuitBreakerRegistry.of(config)
    }
    
    @Bean
    fun retryRegistry(): RetryRegistry {
        val config = RetryConfig.custom()
            .maxAttempts(3)
            .waitDuration(Duration.ofMillis(500))
            .intervalFunction(IntervalFunction.ofExponentialBackoff(500, 2.0))
            .build()
        
        return RetryRegistry.of(config)
    }
    
    @Bean
    fun bulkheadRegistry(): BulkheadRegistry {
        val config = BulkheadConfig.custom()
            .maxConcurrentCalls(10)
            .maxWaitDuration(Duration.ofSeconds(5))
            .build()
        
        return BulkheadRegistry.of(config)
    }
    
    @Bean
    fun timedRegistry(): TimedRegistry {
        val config = TimedConfig.custom()
            .timeoutDuration(Duration.ofSeconds(5))
            .build()
        
        return TimedRegistry.of(config)
    }
    
    @Bean
    fun rateLimiterRegistry(): RateLimiterRegistry {
        val config = RateLimiterConfig.custom()
            .limitRefreshPeriod(Duration.ofSeconds(1))
            .limitForPeriod(100)
            .timeoutDuration(Duration.ofSeconds(5))
            .build()
        
        return RateLimiterRegistry.of(config)
    }
}

@Service
class ResilientUserServiceClient(
    private val restTemplate: RestTemplate,
    private val logger: Logger = LoggerFactory.getLogger(this::class.java)
) {
    private val baseUrl = "http://user-service/api/v1"
    
    @CircuitBreaker(name = "userService", fallbackMethod = "getUserFallback")
    @Retry(name = "userService")
    @Bulkhead(name = "userService", type = Bulkhead.Type.THREADPOOL)
    @Timeout(name = "userService")
    @RateLimiter(name = "userService")
    fun getUser(id: String): UserDto {
        logger.info("Fetching user: $id")
        
        return restTemplate.getForObject(
            "$baseUrl/users/$id",
            UserDto::class.java
        ) ?: throw UserNotFoundException(id)
    }
    
    fun getUserFallback(id: String, ex: Exception): UserDto {
        logger.warn("User service unavailable, returning cached data", ex)
        return UserDto(
            id = id,
            name = "Cached User",
            email = "cached@example.com",
            cached = true
        )
    }
}

// Application properties
/*
resilience4j.circuitbreaker.instances.userService.failure-rate-threshold=50
resilience4j.circuitbreaker.instances.userService.wait-duration-in-open-state=30s
resilience4j.retry.instances.userService.max-attempts=3
resilience4j.retry.instances.userService.wait-duration=500ms
resilience4j.bulkhead.instances.userService.max-concurrent-calls=10
resilience4j.timelimiter.instances.userService.timeout-duration=5s
resilience4j.ratelimiter.instances.userService.limit-for-period=100
*/
```

## Monitoring and Alerting

### Key Metrics

- Circuit breaker state changes
- Retry attempts
- Bulkhead rejections
- Timeout occurrences
- Rate limiter rejections

### Prometheus Queries

```promql
# Circuit breaker state
resilience4j_circuitbreaker_state{name="userService"}

# Failure rate
rate(resilience4j_circuitbreaker_calls_total{name="userService",result="failure"}[5m])

# Retry attempts
rate(resilience4j_retry_calls_total{name="userService"}[5m])

# Bulkhead rejections
rate(resilience4j_bulkhead_calls_total{name="userService",result="rejected"}[5m])
```

## Common Pitfalls

1. **Misconfigured Thresholds**: Too aggressive or too lenient
2. **No Fallback**: Circuit breaker without fallback strategy
3. **Cascading Timeouts**: Timeout too long, causing cascades
4. **Resource Exhaustion**: Bulkhead too large
5. **No Monitoring**: Can't detect resilience pattern failures
6. **Retry Storms**: Retries causing thundering herd
7. **Ignoring Transient Errors**: Not retrying retriable errors

## Related Patterns

- [Synchronous REST Communication](./synchronous-rest-communication.md)
- [Service Mesh Integration](./service-mesh-integration.md)
- [Distributed Tracing](./distributed-tracing-correlation.md)
