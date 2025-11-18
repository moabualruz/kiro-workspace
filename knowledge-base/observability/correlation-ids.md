# Correlation ID Patterns

## Overview

Correlation IDs enable tracking requests across multiple services, making it easier to debug distributed systems and understand end-to-end request flows.

## What is a Correlation ID?

A correlation ID is a unique identifier assigned to a request that flows through all services involved in processing that request. It enables:

- **Request Tracing**: Follow a request across service boundaries
- **Log Correlation**: Find all logs related to a specific request
- **Debugging**: Understand the complete flow of a failed request
- **Performance Analysis**: Measure end-to-end latency

## Types of IDs

### 1. Correlation ID

Unique identifier for the entire request flow across all services.

**Format**: UUID v4

```
correlation_id: 550e8400-e29b-41d4-a716-446655440000
```

### 2. Trace ID

OpenTelemetry trace identifier (32 hex characters).

**Format**: 32 hex characters

```
trace_id: 0af7651916cd43dd8448eb211c80319c
```

### 3. Span ID

OpenTelemetry span identifier (16 hex characters).

**Format**: 16 hex characters

```
span_id: b7ad6b7169203331
```

### 4. Request ID

Service-specific request identifier.

**Format**: UUID v4 or custom format

```
request_id: req_1234567890abcdef
```

## Implementation

### Spring Boot Filter

```kotlin
import org.springframework.stereotype.Component
import org.springframework.web.server.ServerWebExchange
import org.springframework.web.server.WebFilter
import org.springframework.web.server.WebFilterChain
import reactor.core.publisher.Mono
import java.util.UUID
import org.slf4j.MDC
import io.opentelemetry.api.trace.Span
import io.opentelemetry.api.baggage.Baggage

@Component
class CorrelationIdFilter : WebFilter {
    
    companion object {
        const val CORRELATION_ID_HEADER = "X-Correlation-ID"
        const val REQUEST_ID_HEADER = "X-Request-ID"
        const val CORRELATION_ID_MDC_KEY = "correlation_id"
        const val REQUEST_ID_MDC_KEY = "request_id"
    }
    
    override fun filter(exchange: ServerWebExchange, chain: WebFilterChain): Mono<Void> {
        // Get or generate correlation ID
        val correlationId = exchange.request.headers.getFirst(CORRELATION_ID_HEADER)
            ?: UUID.randomUUID().toString()
        
        // Generate request ID (unique per service)
        val requestId = "req_${UUID.randomUUID().toString().replace("-", "")}"
        
        // Add to response headers
        exchange.response.headers.add(CORRELATION_ID_HEADER, correlationId)
        exchange.response.headers.add(REQUEST_ID_HEADER, requestId)
        
        // Add to MDC for logging
        MDC.put(CORRELATION_ID_MDC_KEY, correlationId)
        MDC.put(REQUEST_ID_MDC_KEY, requestId)
        
        // Add to current span
        val span = Span.current()
        span.setAttribute("correlation.id", correlationId)
        span.setAttribute("request.id", requestId)
        
        // Add to baggage for cross-service propagation
        val baggage = Baggage.current()
            .toBuilder()
            .put("correlation.id", correlationId)
            .put("request.id", requestId)
            .build()
        
        return chain.filter(exchange)
            .contextWrite { context ->
                context.put(Baggage::class.java, baggage)
            }
            .doFinally {
                MDC.remove(CORRELATION_ID_MDC_KEY)
                MDC.remove(REQUEST_ID_MDC_KEY)
            }
    }
}
```

### HTTP Client Propagation

```kotlin
import org.springframework.http.HttpHeaders
import org.springframework.stereotype.Component
import org.springframework.web.client.RestTemplate
import io.opentelemetry.api.baggage.Baggage

@Component
class CorrelatingRestTemplate(
    private val restTemplate: RestTemplate
) {
    
    fun <T> postForObject(
        url: String,
        request: Any,
        responseType: Class<T>
    ): T? {
        val headers = HttpHeaders()
        
        // Get correlation ID from baggage
        val baggage = Baggage.current()
        val correlationId = baggage.getEntryValue("correlation.id")
        val requestId = baggage.getEntryValue("request.id")
        
        // Add to headers
        correlationId?.let { headers.set("X-Correlation-ID", it) }
        requestId?.let { headers.set("X-Parent-Request-ID", it) }
        
        // Add trace context (W3C Trace Context)
        val span = Span.current()
        if (span.spanContext.isValid) {
            val traceId = span.spanContext.traceId
            val spanId = span.spanContext.spanId
            headers.set("traceparent", "00-$traceId-$spanId-01")
        }
        
        return restTemplate.postForObject(
            url,
            HttpEntity(request, headers),
            responseType
        )
    }
}
```

### Kafka Message Propagation

```kotlin
import org.apache.kafka.clients.producer.ProducerRecord
import org.springframework.kafka.core.KafkaTemplate
import org.springframework.stereotype.Service
import io.opentelemetry.api.baggage.Baggage
import org.slf4j.MDC

@Service
class EventPublisher(
    private val kafkaTemplate: KafkaTemplate<String, Event>
) {
    
    fun publishEvent(event: Event) {
        val record = ProducerRecord("events", event.id, event)
        
        // Add correlation ID to Kafka headers
        val correlationId = MDC.get("correlation_id")
        correlationId?.let {
            record.headers().add("correlation_id", it.toByteArray())
        }
        
        // Add request ID
        val requestId = MDC.get("request_id")
        requestId?.let {
            record.headers().add("request_id", it.toByteArray())
        }
        
        // Add trace context
        val span = Span.current()
        if (span.spanContext.isValid) {
            record.headers().add("trace_id", span.spanContext.traceId.toByteArray())
            record.headers().add("span_id", span.spanContext.spanId.toByteArray())
        }
        
        kafkaTemplate.send(record)
    }
}

@Service
class EventConsumer {
    
    @KafkaListener(topics = ["events"])
    fun consumeEvent(
        @Payload event: Event,
        @Headers headers: Map<String, Any>
    ) {
        // Extract correlation ID from headers
        val correlationId = headers["correlation_id"]?.let {
            when (it) {
                is ByteArray -> String(it)
                is String -> it
                else -> null
            }
        }
        
        // Set in MDC
        correlationId?.let { MDC.put("correlation_id", it) }
        
        try {
            processEvent(event)
        } finally {
            MDC.remove("correlation_id")
        }
    }
}
```

## Logging with Correlation IDs

### Structured Logging

```kotlin
import net.logstash.logback.argument.StructuredArguments.*
import org.slf4j.LoggerFactory
import org.slf4j.MDC

class OrderService {
    private val logger = LoggerFactory.getLogger(javaClass)
    
    fun createOrder(order: Order) {
        // Correlation ID is automatically in MDC
        logger.info(
            "Creating order",
            kv("event.action", "order.create"),
            kv("order.id", order.id),
            kv("correlation.id", MDC.get("correlation_id")),
            kv("request.id", MDC.get("request_id"))
        )
        
        try {
            processOrder(order)
            
            logger.info(
                "Order created successfully",
                kv("event.action", "order.create"),
                kv("event.outcome", "success"),
                kv("order.id", order.id)
            )
        } catch (e: Exception) {
            logger.error(
                "Failed to create order",
                kv("event.action", "order.create"),
                kv("event.outcome", "failure"),
                kv("order.id", order.id),
                kv("error.type", e.javaClass.simpleName),
                e
            )
            throw e
        }
    }
}
```

### Logback Configuration

```xml
<?xml version="1.0" encoding="UTF-8"?>
<configuration>
    <appender name="CONSOLE" class="ch.qos.logback.core.ConsoleAppender">
        <encoder class="net.logstash.logback.encoder.LogstashEncoder">
            <!-- Include correlation IDs from MDC -->
            <includeMdcKeyName>correlation_id</includeMdcKeyName>
            <includeMdcKeyName>request_id</includeMdcKeyName>
            <includeMdcKeyName>trace_id</includeMdcKeyName>
            <includeMdcKeyName>span_id</includeMdcKeyName>
            <includeMdcKeyName>tenant_id</includeMdcKeyName>
            <includeMdcKeyName>user_id</includeMdcKeyName>
        </encoder>
    </appender>
    
    <root level="INFO">
        <appender-ref ref="CONSOLE"/>
    </root>
</configuration>
```

## Querying by Correlation ID

### Loki Queries

**Find all logs for a request**:

```logql
{service_name=~".*"} 
  | json 
  | correlation_id="550e8400-e29b-41d4-a716-446655440000"
```

**Cross-service request flow**:

```logql
{service_name=~"api-service|payment-service|notification-service"} 
  | json 
  | correlation_id="550e8400-e29b-41d4-a716-446655440000"
  | line_format "{{.`@timestamp`}} [{{.service_name}}] {{.message}}"
```

**Count requests by correlation ID**:

```logql
sum by (correlation_id) (
  count_over_time({service_name="api-service"} | json [1h])
)
```

### Tempo Queries

**Find trace by correlation ID**:

```traceql
{span.correlation.id="550e8400-e29b-41d4-a716-446655440000"}
```

**Find all traces with correlation IDs**:

```traceql
{span.correlation.id != ""}
```

## Flutter Implementation

### Correlation ID Generator

```dart
import 'package:uuid/uuid.dart';

class CorrelationIdManager {
  static final _uuid = Uuid();
  static String? _currentCorrelationId;
  
  static String generate() {
    _currentCorrelationId = _uuid.v4();
    return _currentCorrelationId!;
  }
  
  static String? get current => _currentCorrelationId;
  
  static void set(String correlationId) {
    _currentCorrelationId = correlationId;
  }
  
  static void clear() {
    _currentCorrelationId = null;
  }
}
```

### HTTP Client Interceptor

```dart
import 'package:dio/dio.dart';

class CorrelationIdInterceptor extends Interceptor {
  @override
  void onRequest(RequestOptions options, RequestInterceptorHandler handler) {
    // Get or generate correlation ID
    var correlationId = CorrelationIdManager.current;
    if (correlationId == null) {
      correlationId = CorrelationIdManager.generate();
    }
    
    // Add to headers
    options.headers['X-Correlation-ID'] = correlationId;
    options.headers['X-Request-ID'] = 'req_${Uuid().v4().replaceAll('-', '')}';
    
    // Add trace context if available
    final span = Sentry.getSpan();
    if (span != null) {
      final traceId = span.context.traceId.toString();
      final spanId = span.context.spanId.toString();
      options.headers['traceparent'] = '00-$traceId-$spanId-01';
    }
    
    super.onRequest(options, handler);
  }
  
  @override
  void onResponse(Response response, ResponseInterceptorHandler handler) {
    // Extract correlation ID from response
    final correlationId = response.headers.value('X-Correlation-ID');
    if (correlationId != null) {
      CorrelationIdManager.set(correlationId);
    }
    
    super.onResponse(response, handler);
  }
}
```

### Logging with Correlation IDs

```dart
import 'package:logger/logger.dart';

class AppLogger {
  static final _logger = Logger();
  
  static void info(String message, {Map<String, dynamic>? data}) {
    final enrichedData = {
      ...?data,
      'correlation_id': CorrelationIdManager.current,
    };
    
    _logger.i(message, error: null, stackTrace: null);
    
    // Add to Sentry breadcrumb
    Sentry.addBreadcrumb(
      Breadcrumb(
        message: message,
        level: SentryLevel.info,
        data: enrichedData,
      ),
    );
  }
  
  static void error(
    String message, {
    Object? error,
    StackTrace? stackTrace,
    Map<String, dynamic>? data,
  }) {
    final enrichedData = {
      ...?data,
      'correlation_id': CorrelationIdManager.current,
    };
    
    _logger.e(message, error: error, stackTrace: stackTrace);
    
    if (error != null) {
      Sentry.captureException(
        error,
        stackTrace: stackTrace,
        withScope: (scope) {
          enrichedData.forEach((key, value) {
            scope.setExtra(key, value);
          });
        },
      );
    }
  }
}
```

## Best Practices

### 1. Generate at Entry Point

Generate correlation ID at the first service that receives the request:

```kotlin
val correlationId = request.headers.getFirst("X-Correlation-ID")
    ?: UUID.randomUUID().toString()
```

### 2. Propagate Everywhere

Include correlation ID in:

- HTTP headers
- Message queue headers
- Log entries (MDC)
- Span attributes
- Baggage

### 3. Use Standard Header Names

```
X-Correlation-ID: Request correlation across all services
X-Request-ID: Service-specific request identifier
X-Parent-Request-ID: Parent service's request ID
```

### 4. Include in Responses

Return correlation ID in response headers for client-side debugging:

```kotlin
response.headers.add("X-Correlation-ID", correlationId)
```

### 5. Log at Service Boundaries

Log when entering and exiting services:

```kotlin
logger.info("Received request", kv("correlation.id", correlationId))
// Process request
logger.info("Sending response", kv("correlation.id", correlationId))
```

### 6. Handle Missing IDs Gracefully

```kotlin
val correlationId = MDC.get("correlation_id") ?: "unknown"
```

## Troubleshooting

### Correlation ID Not Propagating

1. **Check filter order** (should be first):

```kotlin
@Order(Ordered.HIGHEST_PRECEDENCE)
class CorrelationIdFilter : WebFilter
```

2. **Verify headers in HTTP requests**:

```kotlin
logger.debug("Outgoing headers: ${request.headers}")
```

3. **Check MDC in async operations**:

```kotlin
MDC.getCopyOfContextMap()?.let { contextMap ->
    MDC.setContextMap(contextMap)
}
```

### Correlation ID Lost in Async Operations

Use MDC context propagation:

```kotlin
import kotlinx.coroutines.withContext
import kotlinx.coroutines.slf4j.MDCContext

suspend fun processAsync() {
    withContext(MDCContext()) {
        // MDC is automatically propagated
        logger.info("Processing async")
    }
}
```

## References

- [Correlation IDs for Microservices](https://www.rapid7.com/blog/post/2016/12/23/the-value-of-correlation-ids/)
- [W3C Trace Context](https://www.w3.org/TR/trace-context/)
- [OpenTelemetry Baggage](https://opentelemetry.io/docs/concepts/signals/baggage/)
- [Spring Cloud Sleuth](https://spring.io/projects/spring-cloud-sleuth)
