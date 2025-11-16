# Distributed Tracing and Correlation

## Overview

Distributed tracing tracks requests across multiple microservices, enabling debugging, performance analysis, and understanding system behavior. Correlation IDs link related operations together.

## Correlation IDs

### Generating Correlation IDs

```kotlin
@Component
class CorrelationIdGenerator {
    fun generateId(): String {
        return UUID.randomUUID().toString()
    }
}

@Component
class CorrelationIdFilter : OncePerRequestFilter() {
    override fun doFilterInternal(
        request: HttpServletRequest,
        response: HttpServletResponse,
        filterChain: FilterChain
    ) {
        // Get or generate correlation ID
        val correlationId = request.getHeader("X-Correlation-Id")
            ?: UUID.randomUUID().toString()
        
        // Store in MDC for logging
        MDC.put("correlationId", correlationId)
        
        // Add to response
        response.addHeader("X-Correlation-Id", correlationId)
        
        try {
            filterChain.doFilter(request, response)
        } finally {
            MDC.remove("correlationId")
        }
    }
}
```

### Propagating Correlation IDs

```kotlin
@Component
class CorrelationIdPropagation : ClientHttpRequestInterceptor {
    override fun intercept(
        request: HttpRequest,
        body: ByteArray,
        execution: ClientHttpRequestExecution
    ): ClientHttpResponse {
        val correlationId = MDC.get("correlationId") ?: UUID.randomUUID().toString()
        request.headers.add("X-Correlation-Id", correlationId)
        
        return execution.execute(request, body)
    }
}

@Configuration
class RestTemplateConfig {
    @Bean
    fun restTemplate(
        correlationIdPropagation: CorrelationIdPropagation
    ): RestTemplate {
        val restTemplate = RestTemplate()
        restTemplate.interceptors.add(correlationIdPropagation)
        return restTemplate
    }
}
```

## OpenTelemetry Integration

### Spring Boot Configuration

```kotlin
@Configuration
class OpenTelemetryConfig {
    @Bean
    fun otelSdkPrometheusMetricReader(): PrometheusMetricReader {
        return PrometheusMetricReader()
    }
    
    @Bean
    fun openTelemetry(
        meterProvider: MeterProvider,
        tracerProvider: TracerProvider
    ): OpenTelemetry {
        return OpenTelemetry.builder()
            .setMeterProvider(meterProvider)
            .setTracerProvider(tracerProvider)
            .setPropagators(
                DefaultContextPropagators.builder()
                    .addTextMapPropagator(W3CTraceContextPropagator())
                    .addTextMapPropagator(W3CBaggagePropagator())
                    .build()
            )
            .build()
    }
}
```

### Application Properties

```yaml
otel:
  exporter:
    otlp:
      endpoint: http://localhost:4317
  sdk:
    disabled: false
  traces:
    exporter: otlp
    sampler: always_on
  metrics:
    exporter: prometheus
  logs:
    exporter: otlp
```

## Tracing Spans

### Creating Spans

```kotlin
@Service
class UserService(
    private val tracer: Tracer
) {
    fun getUser(id: String): UserDto {
        val span = tracer.spanBuilder("getUser")
            .setAttribute("user.id", id)
            .startSpan()
        
        return span.use {
            span.addEvent("Fetching user from database")
            val user = userRepository.findById(id)
            span.addEvent("User fetched successfully")
            user
        }
    }
}
```

### Span Attributes

```kotlin
@Service
class OrderService(
    private val tracer: Tracer
) {
    fun createOrder(order: OrderDto): OrderDto {
        val span = tracer.spanBuilder("createOrder")
            .setAttribute("order.customerId", order.customerId)
            .setAttribute("order.total", order.total)
            .setAttribute("order.itemCount", order.items.size)
            .startSpan()
        
        return span.use {
            // Process order
            val savedOrder = orderRepository.save(order)
            
            span.addEvent("Order created", Attributes.of(
                AttributeKey.stringKey("order.id"), savedOrder.id,
                AttributeKey.stringKey("order.status"), "CREATED"
            ))
            
            savedOrder
        }
    }
}
```

## Trace Context Propagation

### W3C Trace Context

```kotlin
@Component
class TraceContextPropagation : ClientHttpRequestInterceptor {
    override fun intercept(
        request: HttpRequest,
        body: ByteArray,
        execution: ClientHttpRequestExecution
    ): ClientHttpResponse {
        val context = Context.current()
        val span = Span.current()
        
        // Add W3C Trace Context headers
        request.headers.add("traceparent", 
            "00-${span.spanContext.traceId}-${span.spanContext.spanId}-01")
        request.headers.add("tracestate", "")
        
        return execution.execute(request, body)
    }
}
```

### Baggage Propagation

```kotlin
@Component
class BaggagePropagation : ClientHttpRequestInterceptor {
    override fun intercept(
        request: HttpRequest,
        body: ByteArray,
        execution: ClientHttpRequestExecution
    ): ClientHttpResponse {
        val baggage = Baggage.current()
        
        // Add baggage headers
        baggage.asMap().forEach { (key, value) ->
            request.headers.add("baggage", "$key=$value")
        }
        
        return execution.execute(request, body)
    }
}
```

## Structured Logging

### ECS Format

```kotlin
@Configuration
class LoggingConfig {
    @Bean
    fun logstashEncoder(): LogstashEncoder {
        val encoder = LogstashEncoder()
        encoder.setCustomFields(mapOf(
            "service.name" to "user-service",
            "service.version" to "1.0.0"
        ))
        return encoder
    }
}

@Service
class UserService(
    private val logger: Logger = LoggerFactory.getLogger(this::class.java)
) {
    fun getUser(id: String): UserDto {
        val span = Span.current()
        
        logger.info(
            "Fetching user",
            mapOf(
                "trace.id" to span.spanContext.traceId,
                "span.id" to span.spanContext.spanId,
                "user.id" to id
            )
        )
        
        return userRepository.findById(id)
    }
}
```

## Sampling Strategies

### Always On

```yaml
otel:
  traces:
    sampler: always_on
```

### Always Off

```yaml
otel:
  traces:
    sampler: always_off
```

### Probability Sampler

```yaml
otel:
  traces:
    sampler: jaeger_remote
    sampler:
      jaeger:
        remote:
          endpoint: http://localhost:14250
```

### Custom Sampler

```kotlin
@Configuration
class CustomSamplerConfig {
    @Bean
    fun sampler(): Sampler {
        return object : Sampler {
            override fun shouldSample(
                parentContext: Context,
                traceId: String,
                name: String,
                spanKind: SpanKind,
                attributes: Attributes,
                parentLinks: List<Link>
            ): SamplingResult {
                // Sample 10% of requests
                return if (traceId.hashCode() % 10 == 0) {
                    SamplingResult.recordAndSample()
                } else {
                    SamplingResult.drop()
                }
            }
            
            override fun getDescription(): String = "CustomSampler"
        }
    }
}
```

## Kotlin Code Example: Complete Tracing Setup

```kotlin
@Configuration
class TracingConfiguration {
    @Bean
    fun openTelemetry(
        meterProvider: MeterProvider,
        tracerProvider: TracerProvider
    ): OpenTelemetry {
        return OpenTelemetry.builder()
            .setMeterProvider(meterProvider)
            .setTracerProvider(tracerProvider)
            .setPropagators(
                DefaultContextPropagators.builder()
                    .addTextMapPropagator(W3CTraceContextPropagator())
                    .addTextMapPropagator(W3CBaggagePropagator())
                    .build()
            )
            .build()
    }
    
    @Bean
    fun tracer(openTelemetry: OpenTelemetry): Tracer {
        return openTelemetry.getTracer("user-service", "1.0.0")
    }
}

@Component
class CorrelationIdFilter : OncePerRequestFilter() {
    override fun doFilterInternal(
        request: HttpServletRequest,
        response: HttpServletResponse,
        filterChain: FilterChain
    ) {
        val correlationId = request.getHeader("X-Correlation-Id")
            ?: UUID.randomUUID().toString()
        
        MDC.put("correlationId", correlationId)
        response.addHeader("X-Correlation-Id", correlationId)
        
        try {
            filterChain.doFilter(request, response)
        } finally {
            MDC.remove("correlationId")
        }
    }
}

@Component
class TraceContextPropagation : ClientHttpRequestInterceptor {
    override fun intercept(
        request: HttpRequest,
        body: ByteArray,
        execution: ClientHttpRequestExecution
    ): ClientHttpResponse {
        val span = Span.current()
        val correlationId = MDC.get("correlationId") ?: UUID.randomUUID().toString()
        
        request.headers.add("X-Correlation-Id", correlationId)
        request.headers.add("traceparent",
            "00-${span.spanContext.traceId}-${span.spanContext.spanId}-01")
        
        return execution.execute(request, body)
    }
}

@Service
class UserService(
    private val tracer: Tracer,
    private val userRepository: UserRepository,
    private val logger: Logger = LoggerFactory.getLogger(this::class.java)
) {
    fun getUser(id: String): UserDto {
        val span = tracer.spanBuilder("getUser")
            .setAttribute("user.id", id)
            .startSpan()
        
        return span.use {
            val correlationId = MDC.get("correlationId")
            
            logger.info(
                "Fetching user",
                mapOf(
                    "trace.id" to span.spanContext.traceId,
                    "span.id" to span.spanContext.spanId,
                    "correlation.id" to correlationId,
                    "user.id" to id
                )
            )
            
            span.addEvent("Querying database")
            val user = userRepository.findById(id)
            span.addEvent("User found")
            
            user
        }
    }
    
    fun createUser(user: UserDto): UserDto {
        val span = tracer.spanBuilder("createUser")
            .setAttribute("user.email", user.email)
            .startSpan()
        
        return span.use {
            logger.info("Creating user: ${user.email}")
            
            span.addEvent("Validating user data")
            validateUser(user)
            
            span.addEvent("Saving to database")
            val savedUser = userRepository.save(user)
            
            span.addEvent("User created", Attributes.of(
                AttributeKey.stringKey("user.id"), savedUser.id
            ))
            
            savedUser
        }
    }
}

@RestController
@RequestMapping("/api/v1/users")
class UserController(
    private val userService: UserService,
    private val tracer: Tracer
) {
    @GetMapping("/{id}")
    fun getUser(@PathVariable id: String): ResponseEntity<UserDto> {
        val span = tracer.spanBuilder("getUser.http")
            .setAttribute("http.method", "GET")
            .setAttribute("http.url", "/api/v1/users/$id")
            .startSpan()
        
        return span.use {
            val user = userService.getUser(id)
            ResponseEntity.ok(user)
        }
    }
    
    @PostMapping
    fun createUser(@RequestBody user: UserDto): ResponseEntity<UserDto> {
        val span = tracer.spanBuilder("createUser.http")
            .setAttribute("http.method", "POST")
            .setAttribute("http.url", "/api/v1/users")
            .startSpan()
        
        return span.use {
            val savedUser = userService.createUser(user)
            ResponseEntity.status(HttpStatus.CREATED).body(savedUser)
        }
    }
}
```

## Monitoring Traces

### Key Metrics

- Trace latency (p50, p95, p99)
- Span count per trace
- Error rate by span
- Service call graph
- Critical path analysis

### Prometheus Queries

```promql
# Trace latency
histogram_quantile(0.95, rate(trace_duration_seconds_bucket[5m]))

# Error rate
rate(trace_errors_total[5m])

# Service call frequency
rate(span_total{service="user-service"}[5m])
```

## Common Pitfalls

1. **No Correlation IDs**: Can't link related operations
2. **Missing Trace Context**: Traces break at service boundaries
3. **Over-Sampling**: Too many traces, high overhead
4. **Under-Sampling**: Missing important traces
5. **No Structured Logging**: Logs not correlated with traces
6. **Missing Attributes**: Insufficient context in spans
7. **No Monitoring**: Can't detect tracing issues

## Related Patterns

- [Synchronous REST Communication](./synchronous-rest-communication.md)
- [Asynchronous Event-Driven](./asynchronous-event-driven.md)
- [Service Mesh Integration](./service-mesh-integration.md)
- [Observability Stack](../../observability/)
