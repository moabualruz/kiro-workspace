# Observability and Metrics for Real-Time Communication

This guide covers monitoring connection metrics, message throughput, latency tracking, and observability patterns for real-time systems.

## Connection Metrics

### Connection Tracking

```kotlin
// ConnectionMetrics.kt
import io.micrometer.core.instrument.MeterRegistry
import io.micrometer.core.instrument.Counter
import io.micrometer.core.instrument.Gauge
import org.springframework.stereotype.Service
import java.util.concurrent.atomic.AtomicInteger

@Service
class ConnectionMetrics(
    private val meterRegistry: MeterRegistry
) {
    
    private val activeConnections = AtomicInteger(0)
    private val totalConnections = AtomicLong(0)
    private val connectionErrors = AtomicInteger(0)
    
    init {
        Gauge.gauge("websocket.connections.active", activeConnections)
            .register(meterRegistry)
        
        Gauge.gauge("websocket.connections.total", totalConnections)
            .register(meterRegistry)
        
        Gauge.gauge("websocket.connections.errors", connectionErrors)
            .register(meterRegistry)
    }
    
    fun recordConnectionEstablished(tenantId: String) {
        activeConnections.incrementAndGet()
        totalConnections.incrementAndGet()
        
        meterRegistry.counter("websocket.connection.established", "tenant", tenantId)
            .increment()
    }
    
    fun recordConnectionClosed(tenantId: String) {
        activeConnections.decrementAndGet()
        
        meterRegistry.counter("websocket.connection.closed", "tenant", tenantId)
            .increment()
    }
    
    fun recordConnectionError(tenantId: String, errorType: String) {
        connectionErrors.incrementAndGet()
        
        meterRegistry.counter(
            "websocket.connection.error",
            "tenant", tenantId,
            "error_type", errorType
        ).increment()
    }
    
    fun getActiveConnections(): Int = activeConnections.get()
}
```

### Connection Lifecycle Monitoring

```kotlin
// ConnectionLifecycleListener.kt
import org.springframework.context.event.EventListener
import org.springframework.stereotype.Component
import org.springframework.web.socket.messaging.SessionConnectEvent
import org.springframework.web.socket.messaging.SessionDisconnectEvent

@Component
class ConnectionLifecycleListener(
    private val connectionMetrics: ConnectionMetrics
) {
    
    @EventListener
    fun handleConnect(event: SessionConnectEvent) {
        val sessionId = event.message.headers["simpSessionId"] as? String
        val tenantId = event.message.headers["tenantId"] as? String ?: "unknown"
        
        connectionMetrics.recordConnectionEstablished(tenantId)
        println("Connection established: $sessionId for tenant: $tenantId")
    }
    
    @EventListener
    fun handleDisconnect(event: SessionDisconnectEvent) {
        val sessionId = event.sessionId
        val tenantId = event.user?.name ?: "unknown"
        
        connectionMetrics.recordConnectionClosed(tenantId)
        println("Connection closed: $sessionId for tenant: $tenantId")
    }
}
```

---

## Message Metrics

### Message Throughput

```kotlin
// MessageMetrics.kt
import io.micrometer.core.instrument.MeterRegistry
import io.micrometer.core.instrument.Timer
import org.springframework.stereotype.Service
import java.util.concurrent.atomic.AtomicLong

@Service
class MessageMetrics(
    private val meterRegistry: MeterRegistry
) {
    
    private val messagesReceived = AtomicLong(0)
    private val messagesSent = AtomicLong(0)
    private val messageErrors = AtomicLong(0)
    
    fun recordMessageReceived(tenantId: String, messageSize: Int) {
        messagesReceived.incrementAndGet()
        
        meterRegistry.counter("websocket.messages.received", "tenant", tenantId)
            .increment()
        
        meterRegistry.gauge("websocket.message.size", messageSize.toDouble())
    }
    
    fun recordMessageSent(tenantId: String, messageSize: Int) {
        messagesSent.incrementAndGet()
        
        meterRegistry.counter("websocket.messages.sent", "tenant", tenantId)
            .increment()
        
        meterRegistry.gauge("websocket.message.size", messageSize.toDouble())
    }
    
    fun recordMessageError(tenantId: String, errorType: String) {
        messageErrors.incrementAndGet()
        
        meterRegistry.counter(
            "websocket.messages.error",
            "tenant", tenantId,
            "error_type", errorType
        ).increment()
    }
    
    fun recordMessageLatency(tenantId: String, latencyMs: Long) {
        meterRegistry.timer("websocket.message.latency", "tenant", tenantId)
            .record(latencyMs, java.util.concurrent.TimeUnit.MILLISECONDS)
    }
}
```

### Message Handler Instrumentation

```kotlin
// InstrumentedMessageHandler.kt
import org.springframework.messaging.handler.annotation.MessageMapping
import org.springframework.stereotype.Controller
import java.time.Instant

@Controller
class InstrumentedMessageHandler(
    private val messageMetrics: MessageMetrics
) {
    
    @MessageMapping("/chat/send")
    fun sendMessage(@Payload message: ChatMessage) {
        val startTime = Instant.now()
        
        try {
            // Process message
            val messageSize = message.content?.length ?: 0
            messageMetrics.recordMessageReceived(message.tenantId ?: "unknown", messageSize)
            
            // Send response
            messageMetrics.recordMessageSent(message.tenantId ?: "unknown", messageSize)
            
        } catch (e: Exception) {
            messageMetrics.recordMessageError(
                message.tenantId ?: "unknown",
                e.javaClass.simpleName
            )
        } finally {
            val latency = java.time.Duration.between(startTime, Instant.now()).toMillis()
            messageMetrics.recordMessageLatency(message.tenantId ?: "unknown", latency)
        }
    }
}
```

---

## Latency Tracking

### Request-Response Latency

```kotlin
// LatencyTracker.kt
import io.micrometer.core.instrument.MeterRegistry
import io.micrometer.core.instrument.Timer
import org.springframework.stereotype.Service
import java.time.Instant

@Service
class LatencyTracker(
    private val meterRegistry: MeterRegistry
) {
    
    fun trackLatency(
        operation: String,
        tenantId: String,
        block: () -> Unit
    ) {
        val timer = Timer.start()
        
        try {
            block()
        } finally {
            val duration = timer.stop(
                meterRegistry.timer(
                    "operation.latency",
                    "operation", operation,
                    "tenant", tenantId
                )
            )
        }
    }
    
    fun <T> trackLatencyWithResult(
        operation: String,
        tenantId: String,
        block: () -> T
    ): T {
        val timer = Timer.start()
        
        return try {
            block()
        } finally {
            timer.stop(
                meterRegistry.timer(
                    "operation.latency",
                    "operation", operation,
                    "tenant", tenantId
                )
            )
        }
    }
}
```

---

## Distributed Tracing

### OpenTelemetry Integration

```kotlin
// TracingConfiguration.kt
import io.opentelemetry.api.trace.Tracer
import io.opentelemetry.sdk.trace.SdkTracerProvider
import io.opentelemetry.exporter.otlp.trace.OtlpGrpcSpanExporter
import io.opentelemetry.sdk.trace.export.BatchSpanProcessor
import org.springframework.context.annotation.Bean
import org.springframework.context.annotation.Configuration

@Configuration
class TracingConfiguration {
    
    @Bean
    fun tracer(): Tracer {
        val otlpExporter = OtlpGrpcSpanExporter.builder()
            .setEndpoint("http://localhost:4317")
            .build()
        
        val tracerProvider = SdkTracerProvider.builder()
            .addSpanProcessor(BatchSpanProcessor.builder(otlpExporter).build())
            .build()
        
        return tracerProvider.get("websocket-service")
    }
}

// Tracing in Message Handler
@Controller
class TracedMessageHandler(
    private val tracer: Tracer
) {
    
    @MessageMapping("/chat/send")
    fun sendMessage(@Payload message: ChatMessage) {
        val span = tracer.spanBuilder("chat.send")
            .setAttribute("tenant.id", message.tenantId)
            .setAttribute("message.size", message.content?.length ?: 0)
            .startSpan()
        
        try {
            // Process message
        } finally {
            span.end()
        }
    }
}
```

---

## Health Checks

### WebSocket Health Indicator

```kotlin
// WebSocketHealthIndicator.kt
import org.springframework.boot.actuate.health.Health
import org.springframework.boot.actuate.health.HealthIndicator
import org.springframework.stereotype.Component

@Component
class WebSocketHealthIndicator(
    private val connectionMetrics: ConnectionMetrics
) : HealthIndicator {
    
    override fun health(): Health {
        val activeConnections = connectionMetrics.getActiveConnections()
        val maxConnections = 10000
        
        return when {
            activeConnections == 0 -> Health.down()
                .withDetail("activeConnections", activeConnections)
                .build()
            
            activeConnections > maxConnections * 0.9 -> Health.degraded()
                .withDetail("activeConnections", activeConnections)
                .withDetail("maxConnections", maxConnections)
                .withDetail("utilizationPercent", (activeConnections * 100) / maxConnections)
                .build()
            
            else -> Health.up()
                .withDetail("activeConnections", activeConnections)
                .withDetail("maxConnections", maxConnections)
                .withDetail("utilizationPercent", (activeConnections * 100) / maxConnections)
                .build()
        }
    }
}
```

---

## Alerting

### Prometheus Alert Rules

```yaml
# alerts.yml
groups:
  - name: websocket_alerts
    rules:
      - alert: HighConnectionCount
        expr: websocket_connections_active > 8000
        for: 5m
        annotations:
          summary: "High WebSocket connection count"
          description: "Active connections: {{ $value }}"
      
      - alert: HighMessageLatency
        expr: histogram_quantile(0.95, websocket_message_latency) > 1000
        for: 5m
        annotations:
          summary: "High message latency"
          description: "P95 latency: {{ $value }}ms"
      
      - alert: HighErrorRate
        expr: rate(websocket_messages_error[5m]) > 0.01
        for: 5m
        annotations:
          summary: "High error rate"
          description: "Error rate: {{ $value }}"
```

---

## Logging

### Structured Logging

```kotlin
// StructuredLogging.kt
import org.slf4j.Logger
import org.slf4j.LoggerFactory
import org.slf4j.MDC

class StructuredLogging {
    
    companion object {
        private val logger: Logger = LoggerFactory.getLogger(StructuredLogging::class.java)
    }
    
    fun logConnectionEstablished(sessionId: String, tenantId: String, userId: String) {
        MDC.put("sessionId", sessionId)
        MDC.put("tenantId", tenantId)
        MDC.put("userId", userId)
        
        logger.info("Connection established")
        
        MDC.clear()
    }
    
    fun logMessageReceived(
        sessionId: String,
        tenantId: String,
        messageSize: Int,
        latencyMs: Long
    ) {
        MDC.put("sessionId", sessionId)
        MDC.put("tenantId", tenantId)
        MDC.put("messageSize", messageSize.toString())
        MDC.put("latencyMs", latencyMs.toString())
        
        logger.info("Message received")
        
        MDC.clear()
    }
}
```

---

## Dashboards

### Grafana Dashboard JSON

```json
{
  "dashboard": {
    "title": "WebSocket Metrics",
    "panels": [
      {
        "title": "Active Connections",
        "targets": [
          {
            "expr": "websocket_connections_active"
          }
        ]
      },
      {
        "title": "Messages Per Second",
        "targets": [
          {
            "expr": "rate(websocket_messages_received[1m])"
          }
        ]
      },
      {
        "title": "Message Latency (P95)",
        "targets": [
          {
            "expr": "histogram_quantile(0.95, websocket_message_latency)"
          }
        ]
      },
      {
        "title": "Error Rate",
        "targets": [
          {
            "expr": "rate(websocket_messages_error[5m])"
          }
        ]
      }
    ]
  }
}
```

---

## Best Practices

1. **Track Connection Metrics**: Monitor active connections and lifecycle
2. **Measure Message Throughput**: Track messages sent/received
3. **Monitor Latency**: Track P50, P95, P99 latencies
4. **Implement Distributed Tracing**: Use OpenTelemetry for request tracing
5. **Set Up Alerts**: Alert on anomalies and thresholds
6. **Use Structured Logging**: Include context in all logs
7. **Create Dashboards**: Visualize key metrics
8. **Regular Reviews**: Analyze metrics to identify improvements

---

## Related Guides

- [WebSocket Patterns](./websocket-patterns.md)
- [Scaling & High Availability](./scaling-high-availability.md)
- [Security Patterns](./security-patterns.md)

---

**Last Updated**: November 2025
**Research Sources**:

- Micrometer Documentation
- OpenTelemetry Documentation
- Prometheus Best Practices
- Grafana Dashboard Design
