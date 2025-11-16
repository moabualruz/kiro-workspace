# Multi-Tenant Real-Time Communication

This guide covers implementing tenant-specific endpoints, context propagation, and isolation for real-time communication systems.

## Multi-Tenant Architecture

### Tenant Context Propagation

```kotlin
// TenantContext.kt
import java.util.concurrent.ThreadLocal

object TenantContext {
    private val tenantId = ThreadLocal<String>()
    
    fun setTenantId(id: String) {
        tenantId.set(id)
    }
    
    fun getTenantId(): String? {
        return tenantId.get()
    }
    
    fun clear() {
        tenantId.remove()
    }
}

// Usage in service
@Service
class TenantAwareService {
    fun processMessage(message: String) {
        val tenantId = TenantContext.getTenantId()
        println("Processing for tenant: $tenantId")
    }
}
```

### Tenant Extraction from Headers

```kotlin
// TenantHeaderExtractor.kt
import org.springframework.stereotype.Component
import org.springframework.web.servlet.HandlerInterceptor
import javax.servlet.http.HttpServletRequest
import javax.servlet.http.HttpServletResponse

@Component
class TenantHeaderInterceptor : HandlerInterceptor {
    
    override fun preHandle(
        request: HttpServletRequest,
        response: HttpServletResponse,
        handler: Any
    ): Boolean {
        val tenantId = request.getHeader("X-Tenant-ID")
            ?: extractTenantFromJwt(request.getHeader("Authorization"))
            ?: "default"
        
        TenantContext.setTenantId(tenantId)
        return true
    }
    
    override fun afterCompletion(
        request: HttpServletRequest,
        response: HttpServletResponse,
        handler: Any,
        ex: Exception?
    ) {
        TenantContext.clear()
    }
    
    private fun extractTenantFromJwt(authHeader: String?): String? {
        // Parse JWT and extract tenant ID
        return null
    }
}
```

---

## Tenant-Specific WebSocket Routing

### Multi-Tenant STOMP Configuration

```kotlin
// MultiTenantWebSocketConfig.kt
import org.springframework.context.annotation.Configuration
import org.springframework.messaging.simp.config.MessageBrokerRegistry
import org.springframework.web.socket.config.annotation.EnableWebSocketMessageBroker
import org.springframework.web.socket.config.annotation.StompEndpointRegistry
import org.springframework.web.socket.config.annotation.WebSocketMessageBrokerConfigurer

@Configuration
@EnableWebSocketMessageBroker
class MultiTenantWebSocketConfig : WebSocketMessageBrokerConfigurer {
    
    override fun configureMessageBroker(config: MessageBrokerRegistry) {
        config.enableSimpleBroker("/topic", "/queue", "/user")
        config.setApplicationDestinationPrefixes("/app")
        config.setUserDestinationPrefix("/user")
    }
    
    override fun registerStompEndpoints(registry: StompEndpointRegistry) {
        registry.addEndpoint("/ws/{tenantId}")
            .setAllowedOrigins("*")
            .withSockJS()
    }
}
```

### Tenant-Aware Message Routing

```kotlin
// TenantAwareChatController.kt
import org.springframework.messaging.handler.annotation.DestinationVariable
import org.springframework.messaging.handler.annotation.MessageMapping
import org.springframework.messaging.handler.annotation.SendTo
import org.springframework.messaging.simp.SimpMessageHeaderAccessor
import org.springframework.messaging.simp.SimpMessagingTemplate
import org.springframework.stereotype.Controller

@Controller
class TenantAwareChatController(
    private val messagingTemplate: SimpMessagingTemplate
) {
    
    @MessageMapping("/chat/{tenantId}/send")
    fun sendMessage(
        @DestinationVariable tenantId: String,
        @Payload message: ChatMessage,
        headerAccessor: SimpMessageHeaderAccessor
    ) {
        // Verify tenant matches
        val requestTenantId = headerAccessor.getSessionAttributes()?.get("tenantId") as? String
        if (requestTenantId != tenantId) {
            throw SecurityException("Tenant mismatch")
        }
        
        message.tenantId = tenantId
        message.timestamp = System.currentTimeMillis()
        
        // Send to tenant-specific topic
        messagingTemplate.convertAndSend(
            "/topic/tenant/$tenantId/chat",
            message
        )
    }
    
    @MessageMapping("/chat/{tenantId}/subscribe")
    fun subscribe(
        @DestinationVariable tenantId: String,
        headerAccessor: SimpMessageHeaderAccessor
    ) {
        val sessionId = headerAccessor.sessionId
        headerAccessor.getSessionAttributes()?.put("tenantId", tenantId)
        
        val notification = ChatMessage(
            type = "JOIN",
            sender = "SYSTEM",
            content = "User joined",
            tenantId = tenantId,
            timestamp = System.currentTimeMillis()
        )
        
        messagingTemplate.convertAndSend(
            "/topic/tenant/$tenantId/chat",
            notification
        )
    }
}

data class ChatMessage(
    var type: String = "CHAT",
    var sender: String? = null,
    var tenantId: String? = null,
    var content: String? = null,
    var timestamp: Long = 0
)
```

---

## Tenant Isolation Strategies

### Topic-Based Isolation

```kotlin
// TopicBasedIsolation.kt
/**
 * Topic structure for tenant isolation:
 * /topic/tenant/{tenantId}/chat
 * /topic/tenant/{tenantId}/notifications
 * /topic/tenant/{tenantId}/updates
 * 
 * Each tenant only subscribes to their own topics
 */

@Service
class TenantTopicManager {
    
    fun getTenantTopic(tenantId: String, channel: String): String {
        return "/topic/tenant/$tenantId/$channel"
    }
    
    fun getUserTopic(tenantId: String, userId: String): String {
        return "/user/tenant/$tenantId/$userId"
    }
    
    fun validateTenantAccess(tenantId: String, requestTenantId: String): Boolean {
        return tenantId == requestTenantId
    }
}
```

### Queue-Based Isolation

```kotlin
// QueueBasedIsolation.kt
/**
 * Queue structure for tenant isolation:
 * /queue/tenant/{tenantId}/notifications
 * /queue/tenant/{tenantId}/commands
 * 
 * Each user receives messages in their tenant-specific queue
 */

@Service
class TenantQueueManager {
    
    fun sendToUser(
        tenantId: String,
        userId: String,
        message: Any,
        messagingTemplate: SimpMessagingTemplate
    ) {
        val destination = "/queue/tenant/$tenantId/user/$userId"
        messagingTemplate.convertAndSendToUser(userId, destination, message)
    }
    
    fun broadcastToTenant(
        tenantId: String,
        message: Any,
        messagingTemplate: SimpMessagingTemplate
    ) {
        val destination = "/topic/tenant/$tenantId/broadcast"
        messagingTemplate.convertAndSend(destination, message)
    }
}
```

---

## Tenant-Specific MQTT Topics

### Topic Hierarchy

```
tenant/{tenantId}/device/{deviceId}/data
tenant/{tenantId}/device/{deviceId}/status
tenant/{tenantId}/alerts
tenant/{tenantId}/commands
```

### Kotlin Implementation

```kotlin
// TenantMqttPublisher.kt
@Service
class TenantMqttPublisher(
    private val messagingTemplate: MessagingTemplate
) {
    
    fun publishDeviceData(
        tenantId: String,
        deviceId: String,
        data: Map<String, Any>
    ) {
        val topic = "tenant/$tenantId/device/$deviceId/data"
        val payload = objectMapper.writeValueAsString(data)
        
        val message = MessageBuilder
            .withPayload(payload)
            .setHeader(MqttHeaders.TOPIC, topic)
            .setHeader(MqttHeaders.QOS, 1)
            .build()
        
        messagingTemplate.send("mqttOutboundChannel", message)
    }
    
    fun publishAlert(tenantId: String, alert: Alert) {
        val topic = "tenant/$tenantId/alerts"
        val payload = objectMapper.writeValueAsString(alert)
        
        val message = MessageBuilder
            .withPayload(payload)
            .setHeader(MqttHeaders.TOPIC, topic)
            .setHeader(MqttHeaders.QOS, 2)  // Exactly once for alerts
            .build()
        
        messagingTemplate.send("mqttOutboundChannel", message)
    }
}
```

---

## Tenant-Specific gRPC Streaming

### Context Propagation in gRPC

```kotlin
// TenantGrpcInterceptor.kt
import io.grpc.*

class TenantGrpcInterceptor : ServerInterceptor {
    
    companion object {
        val TENANT_ID_KEY = Context.key<String>("tenantId")
    }
    
    override fun <ReqT, RespT> interceptCall(
        call: ServerCall<ReqT, RespT>,
        headers: Metadata,
        next: ServerCallHandler<ReqT, RespT>
    ): ServerCall.Listener<ReqT> {
        val tenantId = headers.get(
            Metadata.Key.of("x-tenant-id", Metadata.ASCII_STRING_MARSHALLER)
        ) ?: "default"
        
        val context = Context.current().withValue(TENANT_ID_KEY, tenantId)
        
        return Contexts.interceptCall(context, call, headers, next)
    }
}

// Usage in service
@GrpcService
class TenantAwareStreamService : StreamServiceGrpc.StreamServiceImplBase() {
    
    override fun streamData(
        request: StreamRequest,
        responseObserver: StreamObserver<DataPoint>
    ) {
        val tenantId = TenantGrpcInterceptor.TENANT_ID_KEY.get()
        println("Streaming for tenant: $tenantId")
        
        // Generate data for specific tenant
    }
}
```

---

## Tenant-Specific SSE

### Multi-Tenant SSE Endpoints

```kotlin
// MultiTenantSseService.kt
@Service
class MultiTenantSseService {
    
    private val tenantEmitters = ConcurrentHashMap<String, MutableList<SseEmitter>>()
    
    fun subscribe(tenantId: String): SseEmitter {
        val emitter = SseEmitter(300000L)
        
        tenantEmitters.computeIfAbsent(tenantId) { mutableListOf() }.add(emitter)
        
        emitter.onCompletion {
            tenantEmitters[tenantId]?.remove(emitter)
        }
        emitter.onTimeout {
            tenantEmitters[tenantId]?.remove(emitter)
        }
        emitter.onError {
            tenantEmitters[tenantId]?.remove(emitter)
        }
        
        return emitter
    }
    
    fun broadcastToTenant(tenantId: String, event: String, data: Any) {
        tenantEmitters[tenantId]?.forEach { emitter ->
            try {
                emitter.send(
                    SseEmitter.event()
                        .id(System.currentTimeMillis().toString())
                        .name(event)
                        .data(data)
                )
            } catch (e: IOException) {
                tenantEmitters[tenantId]?.remove(emitter)
            }
        }
    }
    
    fun broadcastToUser(
        tenantId: String,
        userId: String,
        event: String,
        data: Any
    ) {
        // Send to specific user within tenant
    }
}
```

---

## Data Isolation Verification

### Tenant Validation Interceptor

```kotlin
// TenantValidationInterceptor.kt
import org.springframework.stereotype.Component
import org.springframework.web.servlet.HandlerInterceptor
import javax.servlet.http.HttpServletRequest
import javax.servlet.http.HttpServletResponse

@Component
class TenantValidationInterceptor : HandlerInterceptor {
    
    override fun preHandle(
        request: HttpServletRequest,
        response: HttpServletResponse,
        handler: Any
    ): Boolean {
        val requestTenantId = request.getHeader("X-Tenant-ID")
        val pathTenantId = extractTenantFromPath(request.requestURI)
        
        if (pathTenantId != null && requestTenantId != pathTenantId) {
            response.sendError(HttpServletResponse.SC_FORBIDDEN, "Tenant mismatch")
            return false
        }
        
        return true
    }
    
    private fun extractTenantFromPath(uri: String): String? {
        // Extract tenant ID from URL path
        val regex = Regex("/ws/([^/]+)")
        return regex.find(uri)?.groupValues?.get(1)
    }
}
```

---

## Best Practices

1. **Always Validate Tenant**: Verify tenant ID in every request
2. **Use Topic Hierarchy**: Organize topics by tenant
3. **Isolate Data**: Ensure no cross-tenant data leakage
4. **Propagate Context**: Include tenant ID in all operations
5. **Monitor Access**: Log all cross-tenant access attempts
6. **Test Isolation**: Verify tenant boundaries in tests
7. **Secure Endpoints**: Require authentication and authorization
8. **Audit Changes**: Track all tenant-specific operations

---

## Related Guides

- [WebSocket Patterns](./websocket-patterns.md)
- [Scaling & High Availability](./scaling-high-availability.md)
- [Security Patterns](./security-patterns.md)
- [Observability & Metrics](./observability-metrics.md)

---

**Last Updated**: November 2025
