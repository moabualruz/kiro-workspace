# Real-Time Communication Module

This module provides production-ready real-time communication capabilities including WebSocket, Server-Sent Events (SSE), and gRPC bidirectional streaming.

## Quick Start

### 1. WebSocket Chat

Connect to WebSocket endpoint and send/receive messages:

```javascript
const socket = new SockJS('/ws/chat');
const stompClient = Stomp.over(socket);

stompClient.connect(
  { Authorization: 'Bearer ' + token },
  () => {
    stompClient.subscribe('/topic/tenant/tenant-1/room/room-1', (msg) => {
      console.log(JSON.parse(msg.body));
    });
    
    stompClient.send('/app/chat/tenant-1/room-1', {}, JSON.stringify({
      tenantId: 'tenant-1',
      userId: 'user-1',
      roomId: 'room-1',
      content: 'Hello!'
    }));
  }
);
```

### 2. Server-Sent Events (SSE)

Subscribe to real-time notifications:

```javascript
const eventSource = new EventSource('/api/notifications/tenant-1/user-1/subscribe');

eventSource.addEventListener('notification', (event) => {
  console.log(JSON.parse(event.data));
});
```

### 3. gRPC Bidirectional Streaming

High-performance binary protocol for real-time data:

```kotlin
val stub = ChatServiceGrpc.newStub(channel)
val responseObserver = object : StreamObserver<ChatMessage> {
    override fun onNext(message: ChatMessage) {
        println("Received: ${message.content}")
    }
    override fun onError(t: Throwable) {}
    override fun onCompleted() {}
}

val requestObserver = stub.streamChat(responseObserver)
requestObserver.onNext(chatMessage)
```

## Features

- ✅ **Multi-Tenant Isolation**: Tenant-aware message routing
- ✅ **Rate Limiting**: Token bucket algorithm per user
- ✅ **Observability**: Comprehensive metrics and tracing
- ✅ **Horizontal Scaling**: Redis pub/sub support
- ✅ **Security**: JWT authentication and authorization
- ✅ **Reliability**: Automatic cleanup and error handling
- ✅ **Performance**: Optimized for high throughput

## Module Structure

```
real-time/
├── src/main/kotlin/
│   └── com/example/realtime/
│       ├── infrastructure/
│       │   ├── websocket/          # WebSocket configuration
│       │   ├── sse/                # SSE emitter management
│       │   ├── grpc/               # gRPC service
│       │   ├── ratelimit/          # Rate limiting
│       │   └── observability/      # Metrics
│       └── interfaces/
│           ├── ChatController.kt   # WebSocket handlers
│           └── NotificationController.kt  # SSE endpoints
├── src/main/proto/
│   └── chat.proto                  # gRPC definitions
├── src/test/kotlin/
│   ├── WebSocketIntegrationTest.kt
│   ├── SseIntegrationTest.kt
│   └── RateLimiterTest.kt
├── build.gradle.kts
├── README.md
└── REAL-TIME-COMMUNICATION.md
```

## Configuration

### Application Properties

```yaml
spring:
  websocket:
    enabled: true
    heartbeat: 15000
  redis:
    host: localhost
    port: 6379

grpc:
  server:
    port: 9090
    enable-keep-alive: true
```

## API Endpoints

### WebSocket

- `GET /ws/chat` - Chat endpoint with SockJS fallback
- `GET /ws/notifications` - Notifications endpoint

### REST (Chat Management)

- `GET /api/chat/{tenantId}/connections` - Get active connections
- `POST /api/chat/{tenantId}/broadcast` - Broadcast announcement

### REST (Notifications)

- `GET /api/notifications/{tenantId}/{userId}/subscribe` - Subscribe to SSE
- `POST /api/notifications/{tenantId}/{userId}/send` - Send notification
- `POST /api/notifications/{tenantId}/broadcast` - Broadcast notification
- `GET /api/notifications/{tenantId}/subscribers` - Get subscriber count

### gRPC

- `ChatService.StreamChat` - Bidirectional streaming chat

## Testing

Run tests with:

```bash
./gradlew :modules:real-time:test
```

Tests include:

- WebSocket connection tracking
- SSE emitter management
- Rate limiting enforcement
- Tenant isolation validation

## Performance Considerations

1. **Connection Limits**: Configure based on server capacity
2. **Message Batching**: Batch multiple messages for efficiency
3. **Compression**: Enable for large payloads
4. **Heartbeat**: Adjust based on network conditions
5. **Thread Pool**: Configure executor service size

## Security

- JWT token validation on WebSocket connect
- Tenant isolation enforced at all layers
- Rate limiting prevents abuse
- CORS configuration for WebSocket
- TLS/SSL support for production

## Monitoring

Metrics available in Prometheus:

```promql
realtime_websocket_connections_active
realtime_sse_connections_active
realtime_grpc_streams_active
rate(realtime_websocket_messages_total[1m])
rate(realtime_connection_errors_total[1m])
```

## Troubleshooting

### WebSocket Connection Fails

- Check CORS configuration
- Verify JWT token
- Ensure endpoint is accessible

### SSE Events Not Received

- Verify subscription endpoint
- Check network timeouts
- Ensure server is sending events

### gRPC Connection Issues

- Check gRPC port is open
- Verify proto definitions
- Check TLS certificates

## References

- [REAL-TIME-COMMUNICATION.md](./REAL-TIME-COMMUNICATION.md) - Comprehensive guide
- [Spring WebSocket](https://spring.io/guides/gs/messaging-stomp-websocket/)
- [Server-Sent Events](https://developer.mozilla.org/en-US/docs/Web/API/Server-sent_events)
- [gRPC Java](https://grpc.io/docs/languages/java/)
