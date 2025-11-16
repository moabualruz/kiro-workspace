# API Gateway Patterns

## Overview

An API Gateway is a single entry point for client requests to microservices. It handles routing, composition, protocol translation, authentication, rate limiting, and other cross-cutting concerns.

## Responsibilities

1. **Request Routing**: Route requests to appropriate services
2. **Protocol Translation**: Convert between protocols (REST, gRPC, GraphQL)
3. **Authentication**: Validate credentials and tokens
4. **Rate Limiting**: Prevent abuse and ensure fair usage
5. **Request/Response Transformation**: Modify headers, bodies
6. **Composition**: Combine responses from multiple services
7. **Caching**: Cache responses to reduce backend load
8. **Logging & Monitoring**: Track all requests

## Spring Cloud Gateway

### Basic Configuration

```kotlin
@Configuration
class GatewayConfig {
    @Bean
    fun routeLocator(builder: RouteLocatorBuilder): RouteLocator {
        return builder.routes()
            .route("user-service") { r ->
                r.path("/api/v1/users/**")
                    .uri("http://user-service:8080")
            }
            .route("order-service") { r ->
                r.path("/api/v1/orders/**")
                    .uri("http://order-service:8080")
            }
            .route("payment-service") { r ->
                r.path("/api/v1/payments/**")
                    .uri("http://payment-service:8080")
            }
            .build()
    }
}
```

### YAML Configuration

```yaml
spring:
  cloud:
    gateway:
      routes:
      - id: user-service
        uri: http://user-service:8080
        predicates:
        - Path=/api/v1/users/**
        filters:
        - StripPrefix=2
        
      - id: order-service
        uri: http://order-service:8080
        predicates:
        - Path=/api/v1/orders/**
        filters:
        - StripPrefix=2
        
      - id: payment-service
        uri: http://payment-service:8080
        predicates:
        - Path=/api/v1/payments/**
        filters:
        - StripPrefix=2
```

## Authentication & Authorization

### JWT Validation

```kotlin
@Component
class JwtAuthenticationFilter : GlobalFilter {
    override fun filter(exchange: ServerWebExchange, chain: GatewayFilterChain): Mono<Void> {
        val request = exchange.request
        
        // Skip authentication for public endpoints
        if (isPublicEndpoint(request.path.value())) {
            return chain.filter(exchange)
        }
        
        // Extract JWT from Authorization header
        val authHeader = request.headers.getFirst("Authorization")
        if (authHeader == null || !authHeader.startsWith("Bearer ")) {
            return Mono.error(UnauthorizedException("Missing or invalid Authorization header"))
        }
        
        val token = authHeader.substring(7)
        
        return validateToken(token)
            .flatMap { claims ->
                // Add user info to request
                val newRequest = request.mutate()
                    .header("X-User-Id", claims["sub"] as String)
                    .header("X-User-Roles", claims["roles"] as String)
                    .build()
                
                chain.filter(exchange.mutate().request(newRequest).build())
            }
            .onErrorResume { ex ->
                Mono.error(UnauthorizedException("Invalid token: ${ex.message}"))
            }
    }
    
    private fun validateToken(token: String): Mono<Map<String, Any>> {
        return Mono.fromCallable {
            // Validate JWT signature and expiration
            jwtProvider.validateToken(token)
        }
    }
    
    private fun isPublicEndpoint(path: String): Boolean {
        return path.startsWith("/api/v1/auth/") ||
               path.startsWith("/api/v1/health") ||
               path.startsWith("/api/v1/docs")
    }
}
```

## Rate Limiting

### Token Bucket Algorithm

```kotlin
@Configuration
class RateLimitingConfig {
    @Bean
    fun rateLimitingFilter(): GlobalFilter {
        return GlobalFilter { exchange, chain ->
            val clientId = exchange.request.headers.getFirst("X-Client-Id") ?: "anonymous"
            
            if (rateLimiter.allowRequest(clientId)) {
                chain.filter(exchange)
            } else {
                val response = exchange.response
                response.statusCode = HttpStatus.TOO_MANY_REQUESTS
                response.headers.add("Retry-After", "60")
                response.writeWith(
                    Mono.just(response.bufferFactory().wrap("Rate limit exceeded".toByteArray()))
                )
            }
        }
    }
}

@Service
class RateLimiter {
    private val buckets = ConcurrentHashMap<String, TokenBucket>()
    
    fun allowRequest(clientId: String): Boolean {
        val bucket = buckets.computeIfAbsent(clientId) {
            TokenBucket(capacity = 100, refillRate = 10) // 100 requests, refill 10/sec
        }
        return bucket.tryConsume()
    }
}

data class TokenBucket(
    val capacity: Int,
    val refillRate: Int
) {
    private var tokens = capacity.toDouble()
    private var lastRefillTime = System.currentTimeMillis()
    private val lock = ReentrantLock()
    
    fun tryConsume(): Boolean {
        lock.withLock {
            refill()
            if (tokens >= 1) {
                tokens--
                return true
            }
            return false
        }
    }
    
    private fun refill() {
        val now = System.currentTimeMillis()
        val timePassed = (now - lastRefillTime) / 1000.0
        tokens = minOf(capacity.toDouble(), tokens + timePassed * refillRate)
        lastRefillTime = now
    }
}
```

## Request/Response Transformation

### Header Manipulation

```kotlin
@Configuration
class TransformationConfig {
    @Bean
    fun routeLocator(builder: RouteLocatorBuilder): RouteLocator {
        return builder.routes()
            .route("user-service") { r ->
                r.path("/api/v1/users/**")
                    .filters { f ->
                        f.addRequestHeader("X-Gateway-Version", "1.0")
                        f.addRequestHeader("X-Request-Id", UUID.randomUUID().toString())
                        f.addResponseHeader("X-Gateway-Processed", "true")
                        f.stripPrefix(2)
                    }
                    .uri("http://user-service:8080")
            }
            .build()
    }
}
```

### Body Transformation

```kotlin
@Component
class RequestBodyTransformationFilter : GlobalFilter {
    override fun filter(exchange: ServerWebExchange, chain: GatewayFilterChain): Mono<Void> {
        if (exchange.request.method == HttpMethod.POST) {
            return exchange.request.body
                .flatMap { buffer ->
                    val body = buffer.asInputStream().bufferedReader().readText()
                    val transformed = transformRequest(body)
                    
                    val newRequest = exchange.request.mutate()
                        .body(Mono.just(transformed.toByteArray()))
                        .build()
                    
                    chain.filter(exchange.mutate().request(newRequest).build())
                }
        }
        
        return chain.filter(exchange)
    }
    
    private fun transformRequest(body: String): String {
        // Add timestamp, version, etc.
        val json = JSONObject(body)
        json.put("_timestamp", Instant.now().toString())
        json.put("_version", "1.0")
        return json.toString()
    }
}
```

## Service Composition

### Aggregating Multiple Services

```kotlin
@RestController
@RequestMapping("/api/v1/dashboard")
class DashboardController(
    private val userServiceClient: UserServiceClient,
    private val orderServiceClient: OrderServiceClient,
    private val analyticsServiceClient: AnalyticsServiceClient
) {
    @GetMapping("/{userId}")
    fun getDashboard(@PathVariable userId: String): Mono<DashboardDto> {
        return Mono.zip(
            userServiceClient.getUser(userId),
            orderServiceClient.getOrders(userId),
            analyticsServiceClient.getMetrics(userId)
        ) { user, orders, metrics ->
            DashboardDto(
                user = user,
                orders = orders,
                metrics = metrics
            )
        }
    }
}
```

## Caching

### Response Caching

```kotlin
@Configuration
class CachingConfig {
    @Bean
    fun cachingFilter(): GlobalFilter {
        return GlobalFilter { exchange, chain ->
            val request = exchange.request
            val cacheKey = "${request.method}:${request.path}"
            
            // Check cache for GET requests
            if (request.method == HttpMethod.GET) {
                val cached = cache.getIfPresent(cacheKey)
                if (cached != null) {
                    return@GlobalFilter Mono.just(cached)
                }
            }
            
            chain.filter(exchange)
                .doOnSuccess {
                    // Cache successful responses
                    if (exchange.response.statusCode == HttpStatus.OK) {
                        cache.put(cacheKey, exchange.response)
                    }
                }
        }
    }
}
```

## Circuit Breaker Integration

```kotlin
@Configuration
class CircuitBreakerGatewayConfig {
    @Bean
    fun routeLocator(builder: RouteLocatorBuilder): RouteLocator {
        return builder.routes()
            .route("user-service") { r ->
                r.path("/api/v1/users/**")
                    .filters { f ->
                        f.circuitBreaker { config ->
                            config.setName("userService")
                            config.setFallbackUri("forward:/fallback/user-service")
                        }
                    }
                    .uri("http://user-service:8080")
            }
            .build()
    }
    
    @GetMapping("/fallback/user-service")
    fun userServiceFallback(): ResponseEntity<Map<String, String>> {
        return ResponseEntity.status(HttpStatus.SERVICE_UNAVAILABLE)
            .body(mapOf("message" to "User service temporarily unavailable"))
    }
}
```

## Logging & Monitoring

### Request/Response Logging

```kotlin
@Component
class LoggingFilter : GlobalFilter {
    override fun filter(exchange: ServerWebExchange, chain: GatewayFilterChain): Mono<Void> {
        val startTime = System.currentTimeMillis()
        val request = exchange.request
        
        logger.info(
            "Incoming request: {} {} from {}",
            request.method,
            request.path,
            request.remoteAddress
        )
        
        return chain.filter(exchange)
            .doFinally {
                val duration = System.currentTimeMillis() - startTime
                val response = exchange.response
                
                logger.info(
                    "Request completed: {} {} - Status: {} - Duration: {}ms",
                    request.method,
                    request.path,
                    response.statusCode,
                    duration
                )
            }
    }
}
```

### Metrics Collection

```kotlin
@Component
class MetricsFilter(
    private val meterRegistry: MeterRegistry
) : GlobalFilter {
    override fun filter(exchange: ServerWebExchange, chain: GatewayFilterChain): Mono<Void> {
        val startTime = System.currentTimeMillis()
        val request = exchange.request
        
        return chain.filter(exchange)
            .doFinally {
                val duration = System.currentTimeMillis() - startTime
                val response = exchange.response
                
                Timer.builder("gateway.request")
                    .tag("method", request.method.toString())
                    .tag("path", request.path.value())
                    .tag("status", response.statusCode?.value().toString())
                    .publishPercentiles(0.5, 0.95, 0.99)
                    .register(meterRegistry)
                    .record(duration, TimeUnit.MILLISECONDS)
            }
    }
}
```

## Kotlin Code Example: Complete API Gateway

```kotlin
@SpringBootApplication
class ApiGatewayApplication

fun main(args: Array<String>) {
    runApplication<ApiGatewayApplication>(*args)
}

@Configuration
class GatewayConfiguration {
    @Bean
    fun routeLocator(builder: RouteLocatorBuilder): RouteLocator {
        return builder.routes()
            .route("user-service") { r ->
                r.path("/api/v1/users/**")
                    .filters { f ->
                        f.stripPrefix(2)
                        f.addRequestHeader("X-Service", "user-service")
                        f.circuitBreaker { config ->
                            config.setName("userService")
                            config.setFallbackUri("forward:/fallback/user-service")
                        }
                    }
                    .uri("lb://user-service")
            }
            .route("order-service") { r ->
                r.path("/api/v1/orders/**")
                    .filters { f ->
                        f.stripPrefix(2)
                        f.addRequestHeader("X-Service", "order-service")
                        f.circuitBreaker { config ->
                            config.setName("orderService")
                            config.setFallbackUri("forward:/fallback/order-service")
                        }
                    }
                    .uri("lb://order-service")
            }
            .build()
    }
}

@Component
class AuthenticationFilter : GlobalFilter {
    override fun filter(exchange: ServerWebExchange, chain: GatewayFilterChain): Mono<Void> {
        val request = exchange.request
        
        // Skip auth for public endpoints
        if (request.path.value().startsWith("/api/v1/auth/")) {
            return chain.filter(exchange)
        }
        
        val authHeader = request.headers.getFirst("Authorization")
        if (authHeader == null || !authHeader.startsWith("Bearer ")) {
            return Mono.error(UnauthorizedException("Missing authorization"))
        }
        
        val token = authHeader.substring(7)
        
        return validateToken(token)
            .flatMap { userId ->
                val newRequest = request.mutate()
                    .header("X-User-Id", userId)
                    .build()
                
                chain.filter(exchange.mutate().request(newRequest).build())
            }
    }
    
    private fun validateToken(token: String): Mono<String> {
        return Mono.fromCallable {
            // Validate JWT
            jwtProvider.validateToken(token)
        }
    }
}

@RestController
class FallbackController {
    @GetMapping("/fallback/user-service")
    fun userServiceFallback(): ResponseEntity<Map<String, String>> {
        return ResponseEntity.status(HttpStatus.SERVICE_UNAVAILABLE)
            .body(mapOf("message" to "User service temporarily unavailable"))
    }
    
    @GetMapping("/fallback/order-service")
    fun orderServiceFallback(): ResponseEntity<Map<String, String>> {
        return ResponseEntity.status(HttpStatus.SERVICE_UNAVAILABLE)
            .body(mapOf("message" to "Order service temporarily unavailable"))
    }
}
```

## Common Pitfalls

1. **Single Point of Failure**: No redundancy for gateway
2. **Performance Bottleneck**: Gateway becomes bottleneck
3. **Tight Coupling**: Gateway tightly coupled to services
4. **No Caching**: Missing caching opportunities
5. **Poor Error Handling**: No fallback strategies
6. **Missing Monitoring**: Can't detect gateway issues
7. **Authentication Overhead**: Validating every request

## Related Patterns

- [Service Discovery](./service-discovery.md)
- [Circuit Breakers & Retries](./circuit-breakers-retries.md)
- [Distributed Tracing](./distributed-tracing-correlation.md)
- [Service Mesh Integration](./service-mesh-integration.md)
