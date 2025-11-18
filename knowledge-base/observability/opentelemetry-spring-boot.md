# OpenTelemetry Integration for Spring Boot

## Overview

This guide covers integrating OpenTelemetry into Spring Boot applications for comprehensive observability with traces, metrics, and logs using the OTLP (OpenTelemetry Protocol) exporter.

## Prerequisites

- Spring Boot 3.4+
- Kotlin 2.0+
- OpenTelemetry Collector or compatible backend (Tempo, Jaeger, etc.)

## Dependencies

Add the OpenTelemetry Spring Boot starter to your `build.gradle.kts`:

```kotlin
dependencies {
    // OpenTelemetry Spring Boot Starter (stable as of 2024)
    implementation("io.opentelemetry.instrumentation:opentelemetry-spring-boot-starter:2.10.0")
    
    // Micrometer bridge for metrics (optional but recommended)
    implementation("io.micrometer:micrometer-registry-otlp")
    
    // Spring Boot Actuator for metrics
    implementation("org.springframework.boot:spring-boot-starter-actuator")
    
    // Logback for structured logging
    implementation("net.logstash.logback:logstash-logback-encoder:8.0")
}
```

## Configuration

### Basic OTLP Exporter Configuration

Configure OpenTelemetry in `application.yml`:

```yaml
# OpenTelemetry Configuration
otel:
  sdk:
    disabled: false
  service:
    name: ${spring.application.name}
    version: ${application.version:1.0.0}
  
  # Propagation formats (W3C Trace Context + Baggage)
  propagators: tracecontext,baggage
  
  # OTLP Exporter Configuration
  exporter:
    otlp:
      enabled: true
      endpoint: http://localhost:4318  # HTTP endpoint (gRPC: 4317)
      protocol: http/protobuf          # or 'grpc'
      compression: gzip
      timeout: 10s
      headers:
        # Optional: Add authentication headers
        # authorization: "Bearer ${OTEL_AUTH_TOKEN}"
  
  # Traces Configuration
  traces:
    exporter: otlp
    sampler: parentbased_traceidratio
    sampler.arg: 1.0  # 100% sampling (adjust for production: 0.1 = 10%)
  
  # Metrics Configuration
  metrics:
    exporter: otlp
    export.interval: 60000  # Export every 60 seconds
  
  # Logs Configuration (requires Java agent or manual setup)
  logs:
    exporter: otlp

# Micrometer Configuration (for metrics bridge)
management:
  endpoints:
    web:
      exposure:
        include: health,metrics,prometheus
  metrics:
    export:
      otlp:
        enabled: true
        url: http://localhost:4318/v1/metrics
        step: 60s
  tracing:
    sampling:
      probability: 1.0  # 100% sampling
  otlp:
    tracing:
      endpoint: http://localhost:4318/v1/traces
```

### Environment-Specific Configuration

**Development (`application-local.yml`)**:

```yaml
otel:
  traces:
    sampler.arg: 1.0  # 100% sampling for debugging
  exporter:
    otlp:
      endpoint: http://localhost:4318
```

**Production (`application-prod.yml`)**:

```yaml
otel:
  traces:
    sampler.arg: 0.1  # 10% sampling to reduce overhead
  exporter:
    otlp:
      endpoint: https://otel-collector.production.com:4318
      headers:
        authorization: "Bearer ${OTEL_AUTH_TOKEN}"
```

## Instrumentation

### Automatic Instrumentation

The OpenTelemetry Spring Boot starter provides automatic instrumentation for:

- **HTTP Requests**: Spring MVC, WebFlux controllers
- **Database Calls**: JDBC, R2DBC, JPA/Hibernate
- **Messaging**: Kafka, RabbitMQ, JMS
- **HTTP Clients**: RestTemplate, WebClient, OkHttp
- **Scheduled Tasks**: @Scheduled methods

No code changes required for basic instrumentation!

### Manual Instrumentation

For custom spans and attributes:

```kotlin
import io.opentelemetry.api.trace.Span
import io.opentelemetry.api.trace.Tracer
import io.opentelemetry.context.Context
import org.springframework.stereotype.Service

@Service
class UserService(
    private val tracer: Tracer  // Auto-injected by Spring Boot starter
) {
    
    fun processUser(userId: String): User {
        // Create a custom span
        val span = tracer.spanBuilder("processUser")
            .setAttribute("user.id", userId)
            .setAttribute("operation.type", "user_processing")
            .startSpan()
        
        return try {
            span.makeCurrent().use {
                // Your business logic here
                val user = fetchUser(userId)
                
                // Add more attributes based on results
                span.setAttribute("user.status", user.status)
                span.setAttribute("user.tier", user.tier)
                
                // Add events for significant operations
                span.addEvent("user_validated")
                
                user
            }
        } catch (e: Exception) {
            // Record exceptions
            span.recordException(e)
            span.setAttribute("error", true)
            throw e
        } finally {
            span.end()
        }
    }
    
    private fun fetchUser(userId: String): User {
        // Nested span (automatically linked to parent)
        val span = tracer.spanBuilder("fetchUser")
            .setAttribute("user.id", userId)
            .startSpan()
        
        return span.makeCurrent().use {
            // Database call (automatically instrumented)
            userRepository.findById(userId)
        }.also {
            span.end()
        }
    }
}
```

### Custom Metrics

Create custom metrics using Micrometer (automatically exported via OTLP):

```kotlin
import io.micrometer.core.instrument.MeterRegistry
import io.micrometer.core.instrument.Timer
import org.springframework.stereotype.Service

@Service
class OrderService(
    private val meterRegistry: MeterRegistry
) {
    
    private val orderCounter = meterRegistry.counter(
        "orders.created",
        "type", "online"
    )
    
    private val orderProcessingTimer = Timer.builder("orders.processing.duration")
        .description("Time taken to process orders")
        .tag("service", "order-service")
        .register(meterRegistry)
    
    fun createOrder(order: Order) {
        orderProcessingTimer.record {
            // Process order
            processOrder(order)
            
            // Increment counter
            orderCounter.increment()
        }
    }
    
    // Gauge example (for current values)
    init {
        meterRegistry.gauge(
            "orders.queue.size",
            this,
            { getQueueSize().toDouble() }
        )
    }
    
    private fun getQueueSize(): Int {
        // Return current queue size
        return orderQueue.size
    }
}
```

## Multi-Tenant Context Propagation

Add tenant information to all traces:

```kotlin
import io.opentelemetry.api.trace.Span
import io.opentelemetry.api.baggage.Baggage
import org.springframework.stereotype.Component
import org.springframework.web.server.ServerWebExchange
import org.springframework.web.server.WebFilter
import org.springframework.web.server.WebFilterChain
import reactor.core.publisher.Mono

@Component
class TenantTracingFilter : WebFilter {
    
    override fun filter(exchange: ServerWebExchange, chain: WebFilterChain): Mono<Void> {
        val tenantId = exchange.request.headers.getFirst("X-Tenant-ID")
            ?: return chain.filter(exchange)
        
        // Add tenant to current span
        val span = Span.current()
        span.setAttribute("tenant.id", tenantId)
        
        // Add to baggage for propagation across services
        val baggage = Baggage.current()
            .toBuilder()
            .put("tenant.id", tenantId)
            .build()
        
        return chain.filter(exchange)
            .contextWrite { context ->
                context.put(Baggage::class.java, baggage)
            }
    }
}
```

## Structured Logging with Trace Correlation

Configure Logback to include trace IDs in logs (`logback-spring.xml`):

```xml
<?xml version="1.0" encoding="UTF-8"?>
<configuration>
    <include resource="org/springframework/boot/logging/logback/defaults.xml"/>
    
    <appender name="CONSOLE" class="ch.qos.logback.core.ConsoleAppender">
        <encoder class="net.logstash.logback.encoder.LogstashEncoder">
            <!-- Include trace context -->
            <includeMdcKeyName>trace_id</includeMdcKeyName>
            <includeMdcKeyName>span_id</includeMdcKeyName>
            <includeMdcKeyName>trace_flags</includeMdcKeyName>
            
            <!-- Custom fields -->
            <customFields>{"service":"${spring.application.name}"}</customFields>
        </encoder>
    </appender>
    
    <appender name="OTLP" class="io.opentelemetry.instrumentation.logback.appender.v1_0.OpenTelemetryAppender">
        <captureExperimentalAttributes>true</captureExperimentalAttributes>
        <captureKeyValuePairAttributes>true</captureKeyValuePairAttributes>
    </appender>
    
    <root level="INFO">
        <appender-ref ref="CONSOLE"/>
        <appender-ref ref="OTLP"/>
    </root>
</configuration>
```

Use structured logging in code:

```kotlin
import net.logstash.logback.argument.StructuredArguments.kv
import org.slf4j.LoggerFactory

class UserService {
    private val logger = LoggerFactory.getLogger(javaClass)
    
    fun processUser(userId: String) {
        logger.info(
            "Processing user",
            kv("user.id", userId),
            kv("operation", "user_processing")
        )
        
        try {
            // Process user
        } catch (e: Exception) {
            logger.error(
                "Failed to process user",
                kv("user.id", userId),
                kv("error.type", e.javaClass.simpleName),
                e
            )
        }
    }
}
```

## Sampling Strategies

### Parent-Based Sampling

Respects parent span's sampling decision (recommended for distributed systems):

```yaml
otel:
  traces:
    sampler: parentbased_traceidratio
    sampler.arg: 0.1  # 10% sampling
```

### Always On/Off

```yaml
# Always sample (development)
otel:
  traces:
    sampler: always_on

# Never sample (disable tracing)
otel:
  traces:
    sampler: always_off
```

### Custom Sampling

Implement custom sampler for advanced scenarios:

```kotlin
import io.opentelemetry.sdk.trace.samplers.Sampler
import io.opentelemetry.sdk.trace.samplers.SamplingResult
import io.opentelemetry.api.common.Attributes
import io.opentelemetry.api.trace.SpanKind
import io.opentelemetry.context.Context
import org.springframework.context.annotation.Bean
import org.springframework.context.annotation.Configuration

@Configuration
class TracingConfiguration {
    
    @Bean
    fun customSampler(): Sampler {
        return Sampler { parentContext, traceId, name, spanKind, attributes, parentLinks ->
            // Always sample errors
            if (attributes.get("error") == true) {
                return@Sampler SamplingResult.recordAndSample()
            }
            
            // Always sample specific endpoints
            if (name.contains("/api/critical")) {
                return@Sampler SamplingResult.recordAndSample()
            }
            
            // Sample 10% of other requests
            if (traceId.hashCode() % 10 == 0) {
                SamplingResult.recordAndSample()
            } else {
                SamplingResult.drop()
            }
        }
    }
}
```

## Best Practices

### 1. Use Semantic Conventions

Follow OpenTelemetry semantic conventions for attribute names:

```kotlin
import io.opentelemetry.semconv.SemanticAttributes

span.setAttribute(SemanticAttributes.HTTP_METHOD, "GET")
span.setAttribute(SemanticAttributes.HTTP_STATUS_CODE, 200)
span.setAttribute(SemanticAttributes.DB_SYSTEM, "postgresql")
span.setAttribute(SemanticAttributes.DB_NAME, "users")
```

### 2. Avoid High Cardinality Attributes

```kotlin
// ❌ Bad: High cardinality (unique per request)
span.setAttribute("user.email", "user@example.com")
span.setAttribute("request.timestamp", System.currentTimeMillis())

// ✅ Good: Low cardinality
span.setAttribute("user.tier", "premium")
span.setAttribute("request.type", "api")
```

### 3. Use Span Events for Significant Operations

```kotlin
span.addEvent("cache_miss")
span.addEvent("database_query_started")
span.addEvent("external_api_called", Attributes.of(
    AttributeKey.stringKey("api.name"), "payment-service"
))
```

### 4. Set Span Status Appropriately

```kotlin
import io.opentelemetry.api.trace.StatusCode

try {
    // Operation
    span.setStatus(StatusCode.OK)
} catch (e: ValidationException) {
    // Client error - not a span error
    span.setStatus(StatusCode.OK)
    span.setAttribute("validation.failed", true)
} catch (e: Exception) {
    // Server error - mark span as error
    span.setStatus(StatusCode.ERROR, "Operation failed")
    span.recordException(e)
}
```

### 5. Resource Attributes

Configure resource attributes for service identification:

```yaml
otel:
  resource:
    attributes:
      service.name: ${spring.application.name}
      service.version: ${application.version}
      service.namespace: production
      deployment.environment: ${ENVIRONMENT:local}
      service.instance.id: ${HOSTNAME:localhost}
```

## Troubleshooting

### Traces Not Appearing

1. **Check OTLP endpoint connectivity**:

```bash
curl -v http://localhost:4318/v1/traces
```

2. **Enable debug logging**:

```yaml
logging:
  level:
    io.opentelemetry: DEBUG
    io.micrometer: DEBUG
```

3. **Verify sampling configuration** (ensure not set to `always_off`)

### High Memory Usage

- Reduce sampling rate in production
- Configure batch span processor limits:

```yaml
otel:
  traces:
    exporter:
      batch:
        max-queue-size: 2048
        max-export-batch-size: 512
        schedule-delay: 5000
```

### Missing Spans

- Ensure parent context is propagated in async operations
- Use `Context.current().makeCurrent()` when switching threads

## Performance Considerations

- **Sampling**: Use 10-20% sampling in high-traffic production systems
- **Batch Processing**: OTLP exporter batches spans by default (good for performance)
- **Async Export**: Spans are exported asynchronously (non-blocking)
- **Resource Usage**: Typical overhead is 1-5% CPU and minimal memory

## References

- [OpenTelemetry Spring Boot Starter (Official)](https://opentelemetry.io/blog/2024/spring-starter-stable/)
- [Spring Boot OpenTelemetry Guide](https://spring.io/blog/2024/10/28/lets-use-opentelemetry-with-spring/)
- [OpenTelemetry Semantic Conventions](https://opentelemetry.io/docs/specs/semconv/)
- [OTLP Specification](https://opentelemetry.io/docs/specs/otlp/)
