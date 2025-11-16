# Real-Time Communication Examples

This document provides practical examples for using the real-time communication module.

## WebSocket Chat Example

### 1. HTML Client

```html
<!DOCTYPE html>
<html>
<head>
    <title>Real-Time Chat</title>
    <script src="https://cdn.jsdelivr.net/npm/sockjs-client@1/dist/sockjs.min.js"></script>
    <script src="https://cdn.jsdelivr.net/npm/stompjs@2.3.3/lib/stomp.min.js"></script>
</head>
<body>
    <div id="messages"></div>
    <input type="text" id="messageInput" placeholder="Enter message">
    <button onclick="sendMessage()">Send</button>

    <script>
        let stompClient = null;
        const tenantId = 'tenant-1';
        const roomId = 'room-1';
        const userId = 'user-1';

        function connect() {
            const socket = new SockJS('/ws/chat');
            stompClient = Stomp.over(socket);
            
            stompClient.connect(
                { Authorization: 'Bearer ' + getToken() },
                (frame) => {
                    console.log('Connected:', frame);
                    
                    // Subscribe to room
                    stompClient.subscribe(
                        `/topic/tenant/${tenantId}/room/${roomId}`,
                        (message) => {
                            const msg = JSON.parse(message.body);
                            displayMessage(msg);
                        }
                    );
                },
                (error) => {
                    console.error('Connection error:', error);
                }
            );
        }

        function sendMessage() {
            const input = document.getElementById('messageInput');
            const content = input.value;
            
            if (content.trim()) {
                stompClient.send(
                    `/app/chat/${tenantId}/${roomId}`,
                    {},
                    JSON.stringify({
                        tenantId: tenantId,
                        userId: userId,
                        roomId: roomId,
                        content: content
                    })
                );
                input.value = '';
            }
        }

        function displayMessage(msg) {
            const messagesDiv = document.getElementById('messages');
            const msgElement = document.createElement('div');
            msgElement.textContent = `${msg.userId}: ${msg.content}`;
            messagesDiv.appendChild(msgElement);
        }

        function getToken() {
            // Get JWT token from localStorage or session
            return localStorage.getItem('token');
        }

        // Connect on page load
        window.onload = connect;
    </script>
</body>
</html>
```

### 2. Kotlin Server Handler

```kotlin
@Controller
class ChatController(
    private val messageRouter: MultiTenantMessageRouter,
    private val rateLimiter: RateLimiter,
    private val metrics: RealTimeMetrics
) {

    @MessageMapping("/chat/{tenantId}/{roomId}")
    @SendTo("/topic/tenant/{tenantId}/room/{roomId}")
    fun handleChatMessage(
        @DestinationVariable tenantId: String,
        @DestinationVariable roomId: String,
        @Payload message: ChatMessageDto,
        principal: Principal
    ): ChatMessageDto {
        val userId = principal.name
        
        // Check rate limit
        if (!rateLimiter.allowMessage(userId, tenantId)) {
            throw TooManyMessagesException("Rate limit exceeded")
        }
        
        // Record metrics
        metrics.recordWebSocketMessage()
        
        return message.copy(
            id = UUID.randomUUID().toString(),
            timestamp = Instant.now().toEpochMilli()
        )
    }
}
```

## Server-Sent Events (SSE) Example

### 1. JavaScript Client

```javascript
class NotificationClient {
    constructor(tenantId, userId) {
        this.tenantId = tenantId;
        this.userId = userId;
        this.eventSource = null;
    }

    connect() {
        const url = `/api/notifications/${this.tenantId}/${this.userId}/subscribe`;
        this.eventSource = new EventSource(url);

        this.eventSource.addEventListener('notification', (event) => {
            const notification = JSON.parse(event.data);
            this.handleNotification(notification);
        });

        this.eventSource.addEventListener('alert', (event) => {
            const alert = JSON.parse(event.data);
            this.handleAlert(alert);
        });

        this.eventSource.onerror = () => {
            console.error('SSE connection error');
            this.reconnect();
        };
    }

    handleNotification(notification) {
        console.log('Notification:', notification);
        // Update UI
        this.showNotification(notification.title, notification.message);
    }

    handleAlert(alert) {
        console.log('Alert:', alert);
        // Show alert dialog
        alert(alert.message);
    }

    reconnect() {
        setTimeout(() => {
            console.log('Reconnecting...');
            this.connect();
        }, 5000);
    }

    showNotification(title, message) {
        if ('Notification' in window) {
            new Notification(title, { body: message });
        }
    }

    disconnect() {
        if (this.eventSource) {
            this.eventSource.close();
        }
    }
}

// Usage
const notificationClient = new NotificationClient('tenant-1', 'user-1');
notificationClient.connect();
```

### 2. Kotlin Server Endpoint

```kotlin
@RestController
@RequestMapping("/api/notifications")
class NotificationController(
    private val sseEmitterManager: SseEmitterManager,
    private val metrics: RealTimeMetrics
) {

    @GetMapping("/{tenantId}/{userId}/subscribe", produces = [MediaType.TEXT_EVENT_STREAM_VALUE])
    fun subscribe(
        @PathVariable tenantId: String,
        @PathVariable userId: String
    ): SseEmitter {
        metrics.recordSseConnectionOpened()
        return sseEmitterManager.createEmitter(userId, tenantId)
    }

    @PostMapping("/{tenantId}/{userId}/send")
    fun sendNotification(
        @PathVariable tenantId: String,
        @PathVariable userId: String,
        @RequestBody notification: NotificationDto
    ): ResponseEntity<Map<String, Any>> {
        val event = SseEvent(
            id = UUID.randomUUID().toString(),
            name = notification.type,
            data = notification,
            reconnectTime = 5000L
        )
        
        sseEmitterManager.sendToUser(userId, tenantId, event)
        metrics.recordSseEvent()
        
        return ResponseEntity.ok(mapOf("status" to "sent"))
    }

    @PostMapping("/{tenantId}/broadcast")
    fun broadcastNotification(
        @PathVariable tenantId: String,
        @RequestBody notification: NotificationDto
    ): ResponseEntity<Map<String, Any>> {
        val event = SseEvent(
            id = UUID.randomUUID().toString(),
            name = notification.type,
            data = notification,
            reconnectTime = 5000L
        )
        
        sseEmitterManager.broadcastToTenant(tenantId, event)
        metrics.recordSseEvent()
        
        return ResponseEntity.ok(mapOf("status" to "sent"))
    }
}
```

### 3. Sending Notifications via REST

```bash
# Send to specific user
curl -X POST http://localhost:8080/api/notifications/tenant-1/user-1/send \
  -H "Content-Type: application/json" \
  -d '{
    "type": "alert",
    "title": "Important",
    "message": "Your order has been shipped",
    "data": {"orderId": "12345"}
  }'

# Broadcast to all users in tenant
curl -X POST http://localhost:8080/api/notifications/tenant-1/broadcast \
  -H "Content-Type: application/json" \
  -d '{
    "type": "announcement",
    "title": "System Maintenance",
    "message": "Scheduled maintenance tonight at 2 AM",
    "data": {"duration": "2 hours"}
  }'
```

## gRPC Bidirectional Streaming Example

### 1. Proto Definition

```protobuf
syntax = "proto3";

package com.example.realtime.grpc;

service ChatService {
  rpc StreamChat(stream ChatMessage) returns (stream ChatMessage);
}

message ChatMessage {
  string id = 1;
  string tenant_id = 2;
  string user_id = 3;
  string content = 4;
  int64 timestamp = 5;
  string room_id = 6;
}
```

### 2. Kotlin Server Implementation

```kotlin
@GrpcService
class ChatGrpcService : ChatServiceGrpc.ChatServiceImplBase() {

    private val logger = LoggerFactory.getLogger(javaClass)
    private val roomStreams = ConcurrentHashMap<String, MutableList<StreamObserver<ChatMessage>>>()

    override fun streamChat(responseObserver: StreamObserver<ChatMessage>): StreamObserver<ChatMessage> {
        return object : StreamObserver<ChatMessage> {
            override fun onNext(message: ChatMessage) {
                logger.debug("Received message from ${message.userId}")
                
                val roomKey = "${message.tenantId}:${message.roomId}"
                
                // Register stream for this room
                roomStreams.computeIfAbsent(roomKey) { mutableListOf() }
                    .add(responseObserver)
                
                // Broadcast to all clients in room
                roomStreams[roomKey]?.forEach { observer ->
                    try {
                        observer.onNext(message)
                    } catch (e: Exception) {
                        logger.error("Error sending message", e)
                    }
                }
            }

            override fun onError(t: Throwable) {
                logger.error("Stream error", t)
            }

            override fun onCompleted() {
                logger.debug("Stream completed")
                responseObserver.onCompleted()
            }
        }
    }
}
```

### 3. Kotlin Client Implementation

```kotlin
fun main() {
    val channel = ManagedChannelBuilder
        .forAddress("localhost", 9090)
        .usePlaintext()
        .build()

    val stub = ChatServiceGrpc.newStub(channel)

    val responseObserver = object : StreamObserver<ChatMessage> {
        override fun onNext(message: ChatMessage) {
            println("Received: ${message.userId}: ${message.content}")
        }

        override fun onError(t: Throwable) {
            println("Error: ${t.message}")
        }

        override fun onCompleted() {
            println("Stream completed")
        }
    }

    val requestObserver = stub.streamChat(responseObserver)

    // Send messages
    repeat(5) { i ->
        val message = ChatMessage.newBuilder()
            .setId("msg-$i")
            .setTenantId("tenant-1")
            .setUserId("user-1")
            .setContent("Message $i")
            .setTimestamp(System.currentTimeMillis())
            .setRoomId("room-1")
            .build()

        requestObserver.onNext(message)
        Thread.sleep(1000)
    }

    requestObserver.onCompleted()
    channel.shutdown()
}
```

## Rate Limiting Example

```kotlin
@RestController
@RequestMapping("/api/messages")
class MessageController(
    private val rateLimiter: RateLimiter
) {

    @PostMapping
    fun sendMessage(
        @RequestBody message: MessageDto,
        principal: Principal
    ): ResponseEntity<Map<String, Any>> {
        val userId = principal.name
        val tenantId = getTenantId()
        
        // Check rate limit
        if (!rateLimiter.allowMessage(userId, tenantId)) {
            return ResponseEntity
                .status(HttpStatus.TOO_MANY_REQUESTS)
                .body(mapOf(
                    "error" to "Rate limit exceeded",
                    "remaining" to rateLimiter.getRemainingTokens(userId, tenantId, "message")
                ))
        }
        
        // Process message
        return ResponseEntity.ok(mapOf("status" to "sent"))
    }

    private fun getTenantId(): String {
        // Extract from security context or request
        return "tenant-1"
    }
}
```

## Monitoring Example

```kotlin
@RestController
@RequestMapping("/api/monitoring")
class MonitoringController(
    private val metrics: RealTimeMetrics
) {

    @GetMapping("/stats")
    fun getStats(): Map<String, Any> {
        return mapOf(
            "websocket" to mapOf(
                "active_connections" to metrics.getActiveWebSocketConnections()
            ),
            "sse" to mapOf(
                "active_connections" to metrics.getActiveSseConnections()
            ),
            "grpc" to mapOf(
                "active_streams" to metrics.getActiveGrpcStreams()
            )
        )
    }
}
```

## Testing Example

```kotlin
@SpringBootTest
@AutoConfigureMockMvc
class RealTimeChatTest {

    @Autowired
    private lateinit var mockMvc: MockMvc

    @Autowired
    private lateinit var messageRouter: MultiTenantMessageRouter

    @Test
    fun testChatFlow() {
        val tenantId = "tenant-1"
        val userId = "user-1"
        
        // Track connection
        messageRouter.trackConnection(tenantId, userId, "session-1")
        
        // Verify connection
        val connections = messageRouter.getActiveConnections(tenantId)
        assertTrue(connections.contains("$userId:session-1"))
        
        // Clean up
        messageRouter.removeConnection(tenantId, userId, "session-1")
        assertTrue(messageRouter.getActiveConnections(tenantId).isEmpty())
    }
}
```

## Production Deployment

### Docker Compose

```yaml
version: '3.8'

services:
  app:
    build: .
    ports:
      - "8080:8080"
      - "9090:9090"
    environment:
      SPRING_REDIS_HOST: redis
      SPRING_REDIS_PORT: 6379
    depends_on:
      - redis

  redis:
    image: redis:7-alpine
    ports:
      - "6379:6379"

  prometheus:
    image: prom/prometheus
    ports:
      - "9090:9090"
    volumes:
      - ./prometheus.yml:/etc/prometheus/prometheus.yml

  grafana:
    image: grafana/grafana
    ports:
      - "3000:3000"
    environment:
      GF_SECURITY_ADMIN_PASSWORD: admin
```

### Kubernetes Deployment

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: realtime-app
spec:
  replicas: 3
  selector:
    matchLabels:
      app: realtime-app
  template:
    metadata:
      labels:
        app: realtime-app
    spec:
      containers:
      - name: app
        image: realtime-app:latest
        ports:
        - containerPort: 8080
        - containerPort: 9090
        env:
        - name: SPRING_REDIS_HOST
          value: redis-service
        - name: SPRING_REDIS_PORT
          value: "6379"
        livenessProbe:
          httpGet:
            path: /actuator/health
            port: 8080
          initialDelaySeconds: 30
          periodSeconds: 10
        readinessProbe:
          httpGet:
            path: /actuator/health/readiness
            port: 8080
          initialDelaySeconds: 10
          periodSeconds: 5
```

## Performance Tuning

### Connection Pool Configuration

```yaml
spring:
  redis:
    jedis:
      pool:
        max-active: 50
        max-idle: 20
        min-idle: 10
        max-wait: 2000ms
```

### Thread Pool Configuration

```kotlin
@Configuration
class ThreadPoolConfig {

    @Bean
    fun websocketExecutor(): Executor {
        val executor = ThreadPoolTaskExecutor()
        executor.corePoolSize = 10
        executor.maxPoolSize = 50
        executor.queueCapacity = 100
        executor.threadNamePrefix = "websocket-"
        executor.initialize()
        return executor
    }
}
```

## Troubleshooting

### WebSocket Connection Fails

```bash
# Check WebSocket endpoint
curl -i -N -H "Connection: Upgrade" -H "Upgrade: websocket" \
  http://localhost:8080/ws/chat

# Check logs
docker logs app | grep -i websocket
```

### SSE Events Not Received

```bash
# Test SSE endpoint
curl -N http://localhost:8080/api/notifications/tenant-1/user-1/subscribe

# Send test event
curl -X POST http://localhost:8080/api/notifications/tenant-1/user-1/send \
  -H "Content-Type: application/json" \
  -d '{"type":"test","title":"Test","message":"Test message"}'
```

### gRPC Connection Issues

```bash
# Check gRPC port
netstat -an | grep 9090

# Test with grpcurl
grpcurl -plaintext localhost:9090 list
```
