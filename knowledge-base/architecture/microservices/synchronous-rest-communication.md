# Synchronous REST Communication

## Overview

Synchronous REST communication is the most common pattern for microservices interaction. The client sends a request and waits for a response, maintaining a direct connection between services.

## When to Use

- Simple request-response interactions
- Real-time data requirements
- Public APIs and client-facing endpoints
- Operations requiring immediate feedback
- Queries that don't require eventual consistency

## When NOT to Use

- Long-running operations (use async instead)
- Decoupling requirements (use events instead)
- High-latency scenarios (use async instead)
- Operations that can tolerate delays

## Best Practices

### 1. API Design

**Use RESTful Conventions**:

- `GET /users/{id}` - Retrieve a user
- `POST /users` - Create a user
- `PUT /users/{id}` - Update a user
- `DELETE /users/{id}` - Delete a user

**Versioning Strategy**:

```
/api/v1/users
/api/v2/users
```

**Consistent Response Format**:

```json
{
  "data": { /* resource */ },
  "meta": { "timestamp": "2024-11-16T10:00:00Z" },
  "errors": null
}
```

### 2. Timeout Configuration

Always set explicit timeouts to prevent hanging requests:

```kotlin
// Spring Boot RestTemplate configuration
@Configuration
class RestClientConfig {
    @Bean
    fun restTemplate(): RestTemplate {
        val factory = HttpComponentsClientHttpRequestFactory()
        factory.setConnectTimeout(5000)      // 5 seconds
        factory.setReadTimeout(10000)        // 10 seconds
        return RestTemplate(factory)
    }
}
```

### 3. Error Handling

Implement consistent error responses:

```kotlin
@RestControllerAdvice
class GlobalExceptionHandler {
    @ExceptionHandler(HttpClientErrorException::class)
    fun handleClientError(ex: HttpClientErrorException): ResponseEntity<ErrorResponse> {
        return ResponseEntity
            .status(ex.statusCode)
            .body(ErrorResponse(
                code = ex.statusCode.value(),
                message = ex.message,
                timestamp = Instant.now()
            ))
    }
}
```

### 4. Request/Response Logging

Log all requests and responses for debugging:

```kotlin
@Component
class HttpLoggingFilter : OncePerRequestFilter() {
    override fun doFilterInternal(
        request: HttpServletRequest,
        response: HttpServletResponse,
        filterChain: FilterChain
    ) {
        val startTime = System.currentTimeMillis()
        
        filterChain.doFilter(request, response)
        
        val duration = System.currentTimeMillis() - startTime
        logger.info(
            "HTTP {} {} - Status: {} - Duration: {}ms",
            request.method,
            request.requestURI,
            response.status,
            duration
        )
    }
}
```

### 5. Content Negotiation

Support multiple content types:

```kotlin
@GetMapping("/users/{id}", produces = [MediaType.APPLICATION_JSON_VALUE])
fun getUser(@PathVariable id: String): ResponseEntity<UserDto> {
    return ResponseEntity.ok(userService.findById(id))
}
```

## HTTP Status Codes

Use appropriate status codes:

| Code | Meaning | Use Case |
|------|---------|----------|
| 200 | OK | Successful GET, PUT |
| 201 | Created | Successful POST |
| 204 | No Content | Successful DELETE |
| 400 | Bad Request | Invalid input |
| 401 | Unauthorized | Missing/invalid auth |
| 403 | Forbidden | Insufficient permissions |
| 404 | Not Found | Resource doesn't exist |
| 409 | Conflict | Duplicate resource |
| 500 | Server Error | Unexpected error |
| 503 | Service Unavailable | Temporary outage |

## Resilience Patterns

### Circuit Breaker Pattern

Prevent cascading failures by stopping requests to failing services:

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
        return restTemplate.getForObject(
            "http://user-service/api/v1/users/$id",
            UserDto::class.java
        ) ?: throw UserNotFoundException(id)
    }
    
    fun getUserFallback(id: String, ex: Exception): UserDto {
        logger.warn("User service unavailable, returning cached data for $id")
        return UserDto(id = id, name = "Unknown", email = "unknown@example.com")
    }
}
```

### Retry Pattern

Automatically retry failed requests with exponential backoff:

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

### Bulkhead Pattern

Limit concurrent requests to prevent resource exhaustion:

```kotlin
@Service
class PaymentServiceClient(
    private val restTemplate: RestTemplate
) {
    @Bulkhead(
        name = "paymentService",
        type = Bulkhead.Type.THREADPOOL
    )
    fun processPayment(payment: PaymentDto): PaymentDto {
        return restTemplate.postForObject(
            "http://payment-service/api/v1/payments",
            payment,
            PaymentDto::class.java
        ) ?: throw PaymentProcessingException()
    }
}
```

## Kotlin Code Example: Resilient HTTP Client

```kotlin
@Configuration
class HttpClientConfig {
    @Bean
    fun restTemplate(
        @Value("\${http.client.connect-timeout:5000}") connectTimeout: Int,
        @Value("\${http.client.read-timeout:10000}") readTimeout: Int
    ): RestTemplate {
        val factory = HttpComponentsClientHttpRequestFactory()
        factory.setConnectTimeout(connectTimeout)
        factory.setReadTimeout(readTimeout)
        
        val httpClient = HttpClients.custom()
            .setMaxConnTotal(100)
            .setMaxConnPerRoute(20)
            .build()
        
        factory.setHttpClient(httpClient)
        return RestTemplate(factory)
    }
}

@Service
class ResilientUserServiceClient(
    private val restTemplate: RestTemplate,
    private val logger: Logger = LoggerFactory.getLogger(this::class.java)
) {
    private val baseUrl = "http://user-service/api/v1"
    
    @CircuitBreaker(name = "userService", fallbackMethod = "getUserFallback")
    @Retry(name = "userService", fallbackMethod = "getUserFallback")
    @Bulkhead(name = "userService", type = Bulkhead.Type.THREADPOOL)
    fun getUser(id: String): UserDto {
        logger.info("Fetching user: $id")
        
        return try {
            restTemplate.getForObject(
                "$baseUrl/users/$id",
                UserDto::class.java
            ) ?: throw UserNotFoundException("User $id not found")
        } catch (ex: HttpClientErrorException) {
            when (ex.statusCode) {
                HttpStatus.NOT_FOUND -> throw UserNotFoundException("User $id not found")
                HttpStatus.UNAUTHORIZED -> throw UnauthorizedException("Invalid credentials")
                else -> throw ServiceException("User service error: ${ex.message}")
            }
        }
    }
    
    fun getUserFallback(id: String, ex: Exception): UserDto {
        logger.warn("User service unavailable for $id, returning cached data", ex)
        return UserDto(
            id = id,
            name = "Cached User",
            email = "cached@example.com",
            cached = true
        )
    }
    
    @CircuitBreaker(name = "userService")
    fun createUser(user: UserDto): UserDto {
        logger.info("Creating user: ${user.email}")
        
        return restTemplate.postForObject(
            "$baseUrl/users",
            user,
            UserDto::class.java
        ) ?: throw UserCreationException("Failed to create user")
    }
    
    @CircuitBreaker(name = "userService")
    fun updateUser(id: String, user: UserDto): UserDto {
        logger.info("Updating user: $id")
        
        restTemplate.put("$baseUrl/users/$id", user)
        return user
    }
    
    @CircuitBreaker(name = "userService")
    fun deleteUser(id: String) {
        logger.info("Deleting user: $id")
        restTemplate.delete("$baseUrl/users/$id")
    }
}

// Configuration for Resilience4j
@Configuration
class ResilienceConfig {
    @Bean
    fun circuitBreakerRegistry(): CircuitBreakerRegistry {
        val config = CircuitBreakerConfig.custom()
            .failureRateThreshold(50f)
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
}
```

## Monitoring and Observability

### Metrics to Track

- Request latency (p50, p95, p99)
- Error rate by status code
- Throughput (requests/second)
- Circuit breaker state changes
- Retry attempts

### Example Metrics Configuration

```kotlin
@Component
class HttpMetrics(
    private val meterRegistry: MeterRegistry
) {
    fun recordRequest(
        serviceName: String,
        endpoint: String,
        statusCode: Int,
        duration: Long
    ) {
        Timer.builder("http.request")
            .tag("service", serviceName)
            .tag("endpoint", endpoint)
            .tag("status", statusCode.toString())
            .publishPercentiles(0.5, 0.95, 0.99)
            .register(meterRegistry)
            .record(duration, TimeUnit.MILLISECONDS)
    }
}
```

## Common Pitfalls

1. **No Timeouts**: Always set explicit timeouts
2. **Ignoring Failures**: Implement proper error handling
3. **Tight Coupling**: Use service discovery instead of hardcoded URLs
4. **No Retries**: Implement exponential backoff for transient failures
5. **Missing Observability**: Log and trace all requests
6. **Cascading Failures**: Use circuit breakers to prevent cascade
7. **No Rate Limiting**: Implement rate limiting on both client and server

## Related Patterns

- [Circuit Breakers & Retries](./circuit-breakers-retries.md)
- [Service Discovery](./service-discovery.md)
- [Distributed Tracing](./distributed-tracing-correlation.md)
- [API Gateway Patterns](./api-gateway-patterns.md)
