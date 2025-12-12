# Context Propagation and Correlation Patterns

## Overview

Context propagation ensures that trace context, baggage, and correlation IDs flow across service boundaries, enabling end-to-end observability in distributed systems.

## W3C Trace Context Standard

The W3C Trace Context specification defines how to propagate trace context across services using HTTP headers.

### Traceparent Header

Format: `version-trace_id-parent_id-trace_flags`

```
traceparent: 00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01
             │  │                                │                │
             │  └─ trace-id (32 hex chars)      │                └─ flags (01 = sampled)
             │                                   └─ parent-id (16 hex chars)
             └─ version (00)
```

### Tracestate Header

Vendor-specific trace information:

```
tracestate: tenant=acme-corp,rojo=00f067aa0ba902b7,congo=t61rcWkgMzE
```

## Spring Boot Implementation

### Automatic Propagation

OpenTelemetry Spring Boot starter automatically propagates context:

```kotlin
// No code needed - automatic propagation for:
// - HTTP requests (RestTemplate, WebClient)
// - Kafka messages
// - gRPC calls
// - Database calls
```

### Manual Propagation

For custom scenarios:

```kotlin
import io.opentelemetry.api.baggage.Baggage
import io.opentelemetry.api.trace.Span
import io.opentelemetry.context.Context
import org.springframework.stereotype.Service

@Service
class OrderService(
    private val paymentClient: PaymentClient
) {
    
    fun processOrder(order: Order) {
        // Get current context
        val currentContext = Context.current()
        val span = Span.current()
        
        // Add baggage for cross-service propagation
        val baggage = Baggage.current()
            .toBuilder()
            .put("order.id", order.id)
            .put("order.priority", order.priority.toString())
            .put("tenant.id", order.tenantId)
            .build()
        
        // Make context current for downstream calls
        currentContext.with(baggage).makeCurrent().use {
            // This call will automatically include baggage
            paymentClient.processPayment(order.paymentInfo)
        }
    }
}
```

### HTTP Client with Manual Headers

```kotlin
import org.springframework.http.HttpHeaders
import org.springframework.stereotype.Component
import org.springframework.web.client.RestTemplate
import io.opentelemetry.api.trace.Span

@Component
class ExternalApiClient(
    private val restTemplate: RestTemplate
) {
    
    fun callExternalApi(request: ApiRequest): ApiResponse {
        val span = Span.current()
        val spanContext = span.spanContext
        
        // Build traceparent header
        val traceparent = buildTraceparent(
            traceId = spanContext.traceId,
            spanId = spanContext.spanId,
            sampled = spanContext.isSampled
        )
        
        // Build headers
        val headers = HttpHeaders().apply {
            set("traceparent", traceparent)
            
            // Add baggage
            val baggage = Baggage.current()
            if (!baggage.isEmpty) {
                set("baggage", buildBaggageHeader(baggage))
            }
            
            // Add tenant context
            TenantContext.current()?.let {
                set("X-Tenant-ID", it.tenantId)
            }
        }
        
        return restTemplate.postForObject(
            "https://external-api.com/endpoint",
            HttpEntity(request, headers),
            ApiResponse::class.java
        ) ?: throw ApiException("No response")
    }
    
    private fun buildTraceparent(
        traceId: String,
        spanId: String,
        sampled: Boolean
    ): String {
        val flags = if (sampled) "01" else "00"
        return "00-$traceId-$spanId-$flags"
    }
    
    private fun buildBaggageHeader(baggage: Baggage): String {
        return baggage.asMap().entries.joinToString(",") { (key, value) ->
            "$key=${value.value}"
        }
    }
}
```

### Kafka Message Propagation

```kotlin
import io.opentelemetry.api.trace.Span
import io.opentelemetry.context.Context
import io.opentelemetry.context.propagation.TextMapSetter
import org.apache.kafka.clients.producer.ProducerRecord
import org.springframework.kafka.core.KafkaTemplate
import org.springframework.stereotype.Service

@Service
class EventPublisher(
    private val kafkaTemplate: KafkaTemplate<String, Event>
) {
    
    fun publishEvent(event: Event) {
        val record = ProducerRecord("events", event.id, event)
        
        // Inject trace context into Kafka headers
        val context = Context.current()
        val propagator = GlobalOpenTelemetry.getPropagators().textMapPropagator
        
        propagator.inject(context, record, KafkaHeaderSetter)
        
        // Add tenant context
        TenantContext.current()?.let {
            record.headers().add("tenant.id", it.tenantId.toByteArray())
        }
        
        kafkaTemplate.send(record)
    }
    
    object KafkaHeaderSetter : TextMapSetter<ProducerRecord<String, Event>> {
        override fun set(carrier: ProducerRecord<String, Event>?, key: String, value: String) {
            carrier?.headers()?.add(key, value.toByteArray())
        }
    }
}

@Service
class EventConsumer {
    
    @KafkaListener(topics = ["events"])
    fun consumeEvent(
        @Payload event: Event,
        @Header(KafkaHeaders.RECEIVED_MESSAGE_KEY) key: String,
        @Headers headers: Map<String, Any>
    ) {
        // Extract trace context from Kafka headers
        val context = extractContext(headers)
        
        context.makeCurrent().use {
            // Process event with propagated context
            processEvent(event)
        }
    }
    
    private fun extractContext(headers: Map<String, Any>): Context {
        val propagator = GlobalOpenTelemetry.getPropagators().textMapPropagator
        return propagator.extract(
            Context.current(),
            headers,
            KafkaHeaderGetter
        )
    }
    
    object KafkaHeaderGetter : TextMapGetter<Map<String, Any>> {
        override fun keys(carrier: Map<String, Any>): Iterable<String> {
            return carrier.keys
        }
        
        override fun get(carrier: Map<String, Any>?, key: String): String? {
            val value = carrier?.get(key) ?: return null
            return when (value) {
                is ByteArray -> String(value)
                is String -> value
                else -> value.toString()
            }
        }
    }
}
```

## Flutter Implementation

### HTTP Client Propagation

```dart
import 'package:dio/dio.dart';
import 'package:sentry_flutter/sentry_flutter.dart';

class TracePropagationInterceptor extends Interceptor {
  @override
  void onRequest(RequestOptions options, RequestInterceptorHandler handler) {
    // Get current span
    final span = Sentry.getSpan();
    
    if (span != null) {
      final traceId = span.context.traceId.toString();
      final spanId = span.context.spanId.toString();
      
      // Add W3C Trace Context
      options.headers['traceparent'] = '00-$traceId-$spanId-01';
      
      // Add baggage
      final baggage = _buildBaggage();
      if (baggage.isNotEmpty) {
        options.headers['baggage'] = baggage;
      }
      
      // Add tenant context
      final tenantId = TenantContext.current?.tenantId;
      if (tenantId != null) {
        options.headers['X-Tenant-ID'] = tenantId;
      }
    }
    
    super.onRequest(options, handler);
  }
  
  String _buildBaggage() {
    final items = <String>[];
    
    // Add tenant to baggage
    final tenantId = TenantContext.current?.tenantId;
    if (tenantId != null) {
      items.add('tenant.id=$tenantId');
    }
    
    // Add user context
    final userId = UserContext.current?.userId;
    if (userId != null) {
      items.add('user.id=$userId');
    }
    
    return items.join(',');
  }
}
```

### WebSocket Propagation

```dart
import 'package:web_socket_channel/web_socket_channel.dart';

class TracedWebSocketChannel {
  final WebSocketChannel _channel;
  
  TracedWebSocketChannel(String url) : _channel = WebSocketChannel.connect(
    Uri.parse(url),
  ) {
    _injectTraceContext();
  }
  
  void _injectTraceContext() {
    final span = Sentry.getSpan();
    if (span != null) {
      // Send trace context as first message
      final traceContext = {
        'type': 'trace_context',
        'traceparent': _buildTraceparent(span),
        'tenant_id': TenantContext.current?.tenantId,
      };
      
      _channel.sink.add(jsonEncode(traceContext));
    }
  }
  
  String _buildTraceparent(ISentrySpan span) {
    final traceId = span.context.traceId.toString();
    final spanId = span.context.spanId.toString();
    return '00-$traceId-$spanId-01';
  }
  
  Stream get stream => _channel.stream;
  WebSocketSink get sink => _channel.sink;
}
```

## Baggage Usage

### What to Put in Baggage

Baggage is for cross-service context that doesn't fit in span attributes:

**✅ Good Uses**:

- Tenant ID
- User ID (hashed/anonymized)
- Request priority
- Feature flags
- Correlation IDs
- Business transaction ID

**❌ Avoid**:

- Large payloads (baggage adds overhead to every request)
- Sensitive data (PII, passwords, tokens)
- High-cardinality values (unique per request)

### Spring Boot Baggage Example

```kotlin
import io.opentelemetry.api.baggage.Baggage
import org.springframework.stereotype.Service

@Service
class RequestProcessor {
    
    fun processRequest(request: Request) {
        // Set baggage at entry point
        val baggage = Baggage.current()
            .toBuilder()
            .put("tenant.id", request.tenantId)
            .put("request.priority", request.priority.toString())
            .put("feature.new_ui", request.featureFlags.newUi.toString())
            .build()
        
        baggage.makeCurrent().use {
            // All downstream calls will include this baggage
            validateRequest(request)
            processPayment(request)
            sendNotification(request)
        }
    }
    
    private fun processPayment(request: Request) {
        // Access baggage in downstream service
        val tenantId = Baggage.current().getEntryValue("tenant.id")
        val priority = Baggage.current().getEntryValue("request.priority")
        
        // Use baggage values
        logger.info("Processing payment for tenant: $tenantId, priority: $priority")
    }
}
```

### Reading Baggage in Downstream Services

```kotlin
import io.opentelemetry.api.baggage.Baggage
import org.springframework.web.bind.annotation.PostMapping
import org.springframework.web.bind.annotation.RestController

@RestController
class PaymentController {
    
    @PostMapping("/api/payments")
    fun processPayment(@RequestBody payment: Payment): PaymentResult {
        // Baggage is automatically extracted from HTTP headers
        val baggage = Baggage.current()
        
        val tenantId = baggage.getEntryValue("tenant.id")
        val priority = baggage.getEntryValue("request.priority")
        
        // Use baggage for routing, logging, etc.
        return when (priority) {
            "high" -> processHighPriority(payment, tenantId)
            else -> processNormal(payment, tenantId)
        }
    }
}
```

## Correlation IDs

### Generate Correlation IDs

```kotlin
import org.springframework.stereotype.Component
import org.springframework.web.server.ServerWebExchange
import org.springframework.web.server.WebFilter
import org.springframework.web.server.WebFilterChain
import reactor.core.publisher.Mono
import java.util.UUID

@Component
class CorrelationIdFilter : WebFilter {
    
    companion object {
        const val CORRELATION_ID_HEADER = "X-Correlation-ID"
        const val CORRELATION_ID_MDC_KEY = "correlation_id"
    }
    
    override fun filter(exchange: ServerWebExchange, chain: WebFilterChain): Mono<Void> {
        // Get or generate correlation ID
        val correlationId = exchange.request.headers.getFirst(CORRELATION_ID_HEADER)
            ?: UUID.randomUUID().toString()
        
        // Add to response headers
        exchange.response.headers.add(CORRELATION_ID_HEADER, correlationId)
        
        // Add to MDC for logging
        MDC.put(CORRELATION_ID_MDC_KEY, correlationId)
        
        // Add to span
        val span = Span.current()
        span.setAttribute("correlation.id", correlationId)
        
        // Add to baggage for propagation
        val baggage = Baggage.current()
            .toBuilder()
            .put("correlation.id", correlationId)
            .build()
        
        return chain.filter(exchange)
            .contextWrite { context ->
                context.put(Baggage::class.java, baggage)
            }
            .doFinally {
                MDC.remove(CORRELATION_ID_MDC_KEY)
            }
    }
}
```

### Use Correlation IDs in Logs

```kotlin
import org.slf4j.LoggerFactory
import org.slf4j.MDC

class UserService {
    private val logger = LoggerFactory.getLogger(javaClass)
    
    fun processUser(userId: String) {
        // Correlation ID is automatically in MDC
        logger.info("Processing user: $userId")
        // Log output: [correlation_id=abc-123] Processing user: user-456
        
        try {
            // Process user
        } catch (e: Exception) {
            logger.error("Failed to process user: $userId", e)
            // Log output: [correlation_id=abc-123] Failed to process user: user-456
        }
    }
}
```

## Async Context Propagation

### CompletableFuture

```kotlin
import io.opentelemetry.context.Context
import java.util.concurrent.CompletableFuture

class AsyncService {
    
    fun processAsync(data: Data): CompletableFuture<Result> {
        // Capture current context
        val context = Context.current()
        
        return CompletableFuture.supplyAsync {
            // Make context current in async thread
            context.makeCurrent().use {
                // Process with propagated context
                processData(data)
            }
        }
    }
}
```

### Kotlin Coroutines

```kotlin
import io.opentelemetry.context.Context
import io.opentelemetry.extension.kotlin.asContextElement
import kotlinx.coroutines.withContext

class CoroutineService {
    
    suspend fun processAsync(data: Data): Result {
        // Context is automatically propagated with asContextElement
        return withContext(Context.current().asContextElement()) {
            processData(data)
        }
    }
}
```

## Best Practices

### 1. Always Propagate Context

Ensure context flows through all service boundaries:

- HTTP requests
- Message queues
- gRPC calls
- Database calls
- Async operations

### 2. Use Standard Headers

Stick to W3C Trace Context standard:

- `traceparent` for trace context
- `tracestate` for vendor-specific data
- `baggage` for cross-service context

### 3. Keep Baggage Small

Baggage adds overhead to every request:

- Limit to essential context (< 1KB)
- Use short keys and values
- Avoid high-cardinality data

### 4. Validate Incoming Context

```kotlin
fun validateTraceContext(traceparent: String?): Boolean {
    if (traceparent == null) return false
    
    // Format: 00-{trace-id}-{parent-id}-{flags}
    val parts = traceparent.split("-")
    if (parts.size != 4) return false
    
    val version = parts[0]
    val traceId = parts[1]
    val parentId = parts[2]
    
    return version == "00" && 
           traceId.length == 32 && 
           parentId.length == 16
}
```

### 5. Handle Missing Context Gracefully

```kotlin
fun processRequest(request: Request) {
    val span = Span.current()
    
    if (!span.spanContext.isValid) {
        // No parent context - start new trace
        logger.warn("No trace context found, starting new trace")
    }
    
    // Continue processing
}
```

## Troubleshooting

### Context Not Propagating

1. **Check propagator configuration**:

```yaml
otel:
  propagators: tracecontext,baggage  # Ensure both are enabled
```

2. **Verify headers in HTTP requests**:

```kotlin
logger.debug("Outgoing headers: ${request.headers}")
```

3. **Check async context handling**:

```kotlin
// Ensure context is made current in async operations
Context.current().makeCurrent().use {
    // Async work
}
```

### Baggage Not Available

1. **Verify baggage is set**:

```kotlin
val baggage = Baggage.current()
logger.debug("Baggage entries: ${baggage.asMap()}")
```

2. **Check baggage size limits** (some systems limit baggage size)

3. **Ensure baggage propagator is enabled**:

```yaml
otel:
  propagators: tracecontext,baggage  # Must include 'baggage'
```

## References

- [W3C Trace Context Specification](https://www.w3.org/TR/trace-context/)
- [W3C Baggage Specification](https://www.w3.org/TR/baggage/)
- [OpenTelemetry Context Propagation](https://opentelemetry.io/docs/concepts/context-propagation/)
- [OpenTelemetry Baggage API](https://opentelemetry.io/docs/specs/otel/baggage/api/)
