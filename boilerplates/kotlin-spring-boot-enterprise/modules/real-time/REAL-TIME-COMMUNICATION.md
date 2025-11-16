# Real-Time Communication Module

This module provides comprehensive real-time communication capabilities for the Spring Boot enterprise boilerplate, supporting WebSocket, Server-Sent Events (SSE), and gRPC bidirectional streaming.

## Overview

The real-time communication module enables:

- **WebSocket with STOMP**: Bidirectional messaging with message broker support
- **Server-Sent Events (SSE)**: Unidirectional server-to-client notifications
- **gRPC Bidirectional Streaming**: High-performance binary protocol for real-time data exchange
- **Multi-Tenant Isolation**: Tenant-aware message routing and connection management
- **Rate Limiting**: Prevent abuse and ensure fair resource allocation
- **Observability**: Comprehensive metrics for monitoring connections and messages
- **Horizontal Scaling**: Redis pub/sub support for distributed deployments

## Architecture

### Components

1. **WebSocket Configuration** (`WebSocketConfig.kt`)
   - STOMP message broker setup
   - Endpoint registration
   - SockJS fallback support

2. **Multi-Tenant Message Router** (`MultiTenantMessageRouter.kt`)
   - Tenant-aware message routing
   - User-specific and broadcast messaging
   - Connection tracking

3. **SSE Emitter Manager** (`SseEmitterManager.kt`)
   - Server-Sent Events management
   - Automatic cleanup on timeout/error
   - Tenant-aware event broadcasting

4. **gRPC Chat Service** (`ChatGrpcService.kt`)
   - Bidirectional streaming implementation
   - Room-based message broadcasting
   - Tenant isolation

5. **Rate Limiter** (`RateLimiter.kt`)
   - Token bucket algorithm
   - Per-user rate limits
   - Tenant-isolated quotas

6. **Observability Metrics** (`RealTimeMetrics.kt`)
   - Connection tracking
   - Message counters
   - Latency measurements

## Usage

### WebSocket Chat

#### Client Connection

```javascript
// Connect to WebSocket endpoint
const socket = new SockJS('/ws/chat');
const stompClient = Stomp.over(socket);

stompClient.connect(
  { Authorization: 'Bearer ' + token },
  (frame) => {
    console.log('Connected:', frame);
    
    // Subscribe to room
    stompClient.subscribe(
      '/topic/tenant/tenant-1/room/room-1',
      (message) => {
        console.log('Message:', JSON.parse(message.body));
      }
    );
  }
);
```

#### Send Message

```javascript
stompClient.send(
  '/app/chat/tenant-1/room-1',
  {},
  JSON.stringify({
    tenantId: 'tenant-1',
    userId: 'user-1',
    roomId: 'room-1',
    content: 'Hello, World!'
  })
);
```

#### Server-Side Handler

```kotlin
@MessageMapping("/chat/{tenantId}/{roomId}")
@SendTo("/topic/tenant/{tenantId}/room/{roomId}")
fun handleChatMessage(
    @DestinationVariable tenantId: String,
    @DestinationVariable roomId: String,
    @Payload message: ChatMessageDto
): ChatMessageDto {
    return message.copy(
        id = UUID.randomUUID().toString(),
        timestamp = Instant.now().toEpochMilli()
    )
}
```

### Server-Sent Events (SSE)

#### Client Connection

```javascript
// Subscribe to notifications
const eventSource = new EventSource(
  '/api/notifications/tenant-1/user-1/subscribe'
);

eventSource.addEventListener('notification', (event) => {
  const notification = JSON.parse(event.data);
  console.log('Notification:', notification);
});

eventSource.onerror = () => {
  console.error('SSE connection error');
  eventSource.close();
};
```

#### Send Notification

```bash
curl -X POST http://localhost:8080/api/notifications/tenant-1/user-1/send \
  -H "Content-Type: application/json" \
  -d '{
    "type": "alert",
    "title": "Important",
    "message": "This is a notification"
  }'
```

#### Broadcast to Tenant

```bash
curl -X POST http://localhost:8080/api/notifications/tenant-1/broadcast \
  -H "Content-Type: application/json" \
  -d '{
    "type": "announcement",
    "title": "System Update",
    "message": "Maintenance scheduled for tonight"
  }'
```

### gRPC Bidirectional Streaming

#### Proto Definition

```protobuf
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

#### Client Implementation

```kotlin
val channel = ManagedChannelBuilder
    .forAddress("localhost", 9090)
    .usePlaintext()
    .build()

val stub = ChatServiceGrpc.newStub(channel)

val responseObserver = object : StreamObserver<ChatMessage> {
    override fun onNext(message: ChatMessage) {
        println("Received: ${message.content}")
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
requestObserver.onNext(ChatMessage.newBuilder()
    .setId("msg-1")
    .setTenantId("tenant-1")
    .setUserId("user-1")
    .setContent("Hello from gRPC")
    .setTimestamp(System.currentTimeMillis())
    .setRoomId("room-1")
    .build())
```

## Multi-Tenant Isolation

All real-time communication is tenant-aware:

```kotlin
// Send to specific user in tenant
messageRouter.sendToUser(
    tenantId = "tenant-1",
    userId = "user-1",
    destination = "/queue/messages",
    payload = message
)

// Broadcast to all users in tenant
messageRouter.broadcastToTenant(
    tenantId = "tenant-1",
    destination = "/announcements",
    payload = announcement
)

// Send to group within tenant
messageRouter.sendToGroup(
    tenantId = "tenant-1",
    groupId = "group-1",
    destination = "/topic/group-updates",
    payload = update
)
```

## Rate Limiting

Rate limits are enforced per user per tenant:

```kotlin
// Check connection limit (10 per minute)
if (!rateLimiter.allowConnection(userId, tenantId)) {
    throw TooManyConnectionsException()
}

// Check message limit (100 per minute)
if (!rateLimiter.allowMessage(userId, tenantId)) {
    throw TooManyMessagesException()
}

// Check broadcast limit (5 per minute)
if (!rateLimiter.allowBroadcast(userId, tenantId)) {
    throw TooManyBroadcastsException()
}

// Get remaining tokens
val remaining = rateLimiter.getRemainingTokens(userId, tenantId, "message")
```

## Observability

### Metrics

The module exposes the following metrics:

- `realtime.websocket.connections.active`: Active WebSocket connections
- `realtime.sse.connections.active`: Active SSE connections
- `realtime.grpc.streams.active`: Active gRPC streams
- `realtime.websocket.messages.total`: Total WebSocket messages
- `realtime.sse.events.total`: Total SSE events
- `realtime.grpc.messages.total`: Total gRPC messages
- `realtime.connection.errors.total`: Total connection errors
- `realtime.message.latency`: Message processing latency

### Prometheus Queries

```promql
# Active connections
realtime_websocket_connections_active
realtime_sse_connections_active
realtime_grpc_streams_active

# Message throughput
rate(realtime_websocket_messages_total[1m])
rate(realtime_sse_events_total[1m])
rate(realtime_grpc_messages_total[1m])

# Error rate
rate(realtime_connection_errors_total[1m])

# Latency percentiles
histogram_quantile(0.95, realtime_message_latency_bucket)
```

## Horizontal Scaling

### Redis Pub/Sub Configuration

For microservices mode with multiple instances:

```yaml
spring:
  redis:
    host: redis-broker
    port: 6379
  websocket:
    broker:
      type: redis
      relay-host: redis-broker
      relay-port: 61613
```

Update `WebSocketConfig.kt`:

```kotlin
override fun configureMessageBroker(config: MessageBrokerRegistry) {
    config.enableStompBrokerRelay("/topic", "/queue")
        .setRelayHost("redis-broker")
        .setRelayPort(61613)
        .setClientLogin("guest")
        .setClientPasscode("guest")
}
```

### Load Balancer Configuration

For sticky sessions (recommended for WebSocket):

```nginx
upstream websocket_backend {
    server app1:8080;
    server app2:8080;
    server app3:8080;
    
    # Sticky sessions by IP
    hash $remote_addr consistent;
}

server {
    listen 80;
    
    location /ws/ {
        proxy_pass http://websocket_backend;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```

## Configuration

### Application Properties

```yaml
# WebSocket
spring:
  websocket:
    enabled: true
    heartbeat: 15000
    
# gRPC
grpc:
  server:
    port: 9090
    enable-keep-alive: true
    keep-alive-time: 30s
    keep-alive-timeout: 5s
    
# Rate Limiting
realtime:
  ratelimit:
    connection:
      capacity: 10
      duration: 1m
    message:
      capacity: 100
      duration: 1m
    broadcast:
      capacity: 5
      duration: 1m
```

## Testing

### WebSocket Integration Test

```kotlin
@SpringBootTest
@AutoConfigureMockMvc
class WebSocketIntegrationTest {
    
    @Autowired
    private lateinit var messageRouter: MultiTenantMessageRouter
    
    @Test
    fun testTrackConnection() {
        messageRouter.trackConnection("tenant-1", "user-1", "session-1")
        val connections = messageRouter.getActiveConnections("tenant-1")
        assertTrue(connections.contains("user-1:session-1"))
    }
}
```

### SSE Integration Test

```kotlin
@SpringBootTest
class SseIntegrationTest {
    
    @Autowired
    private lateinit var sseEmitterManager: SseEmitterManager
    
    @Test
    fun testCreateEmitter() {
        val emitter = sseEmitterManager.createEmitter("user-1", "tenant-1")
        assertNotNull(emitter)
    }
}
```

### Rate Limiter Test

```kotlin
@SpringBootTest
class RateLimiterTest {
    
    @Autowired
    private lateinit var rateLimiter: RateLimiter
    
    @Test
    fun testConnectionRateLimit() {
        repeat(10) {
            assertTrue(rateLimiter.allowConnection("user-1", "tenant-1"))
        }
        assertFalse(rateLimiter.allowConnection("user-1", "tenant-1"))
    }
}
```

## Security Considerations

1. **Authentication**: All WebSocket connections require JWT token validation
2. **Tenant Isolation**: Messages are routed only to authorized tenants
3. **Rate Limiting**: Prevents DoS attacks and resource exhaustion
4. **CORS**: Configure allowed origins for WebSocket endpoints
5. **TLS/SSL**: Use secure WebSocket (WSS) in production

## Performance Tuning

1. **Connection Pooling**: Configure Redis connection pool size
2. **Message Batching**: Batch multiple messages for efficiency
3. **Compression**: Enable message compression for large payloads
4. **Heartbeat**: Adjust heartbeat interval based on network conditions
5. **Thread Pool**: Configure executor service for async operations

## Troubleshooting

### WebSocket Connection Fails

- Check CORS configuration
- Verify JWT token validity
- Ensure WebSocket endpoint is accessible
- Check firewall rules for WebSocket ports

### SSE Events Not Received

- Verify client is subscribed to correct endpoint
- Check for network timeouts
- Ensure server is sending events
- Verify tenant ID in URL

### gRPC Connection Issues

- Check gRPC port is open
- Verify proto definitions match
- Ensure TLS certificates are valid
- Check for network connectivity

## References

- [Spring WebSocket Documentation](https://spring.io/guides/gs/messaging-stomp-websocket/)
- [Server-Sent Events (MDN)](https://developer.mozilla.org/en-US/docs/Web/API/Server-sent_events)
- [gRPC Java Documentation](https://grpc.io/docs/languages/java/)
- [Redis Pub/Sub](https://redis.io/docs/manual/pubsub/)
- [Bucket4j Rate Limiting](https://github.com/vladimir-bukhtoyarov/bucket4j)
