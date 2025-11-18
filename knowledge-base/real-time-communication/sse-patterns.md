# Server-Sent Events (SSE) Patterns

This guide covers Server-Sent Events implementation, automatic reconnection, use cases, and integration with Spring Boot for server-to-client communication.

## SSE Fundamentals

### What is SSE?

Server-Sent Events (SSE) is a unidirectional communication protocol where the server pushes updates to clients over HTTP.

**Key Characteristics**:

- Server-to-client only (unidirectional)
- HTTP-based (works with existing infrastructure)
- Automatic reconnection
- Text-based (easy to debug)
- Simple to implement
- Stateless (easy to scale)

### SSE vs WebSocket

| Feature | SSE | WebSocket |
|---------|-----|-----------|
| Direction | Server→Client | Bidirectional |
| Protocol | HTTP | WebSocket |
| Reconnection | Automatic | Manual |
| Complexity | Simple | Medium |
| Scaling | Easy | Challenging |
| Use Case | Notifications | Chat, real-time |

---

## Spring Boot SSE Implementation

### Basic SSE Endpoint

```kotlin
// SseController.kt
import org.springframework.http.MediaType
import org.springframework.web.bind.annotation.GetMapping
import org.springframework.web.bind.annotation.RestController
import org.springframework.web.servlet.mvc.method.annotation.SseEmitter
import java.io.IOException
import java.util.concurrent.CopyOnWriteArrayList

@RestController
class SseController {
    
    private val emitters = CopyOnWriteArrayList<SseEmitter>()
    
    @GetMapping("/subscribe", produces = [MediaType.TEXT_EVENT_STREAM_VALUE])
    fun subscribe(): SseEmitter {
        val emitter = SseEmitter(300000L)  // 5 minute timeout
        emitters.add(emitter)
        
        emitter.onCompletion { emitters.remove(emitter) }
        emitter.onTimeout { emitters.remove(emitter) }
        emitter.onError { throwable -> emitters.remove(emitter) }
        
        return emitter
    }
    
    fun broadcastEvent(event: String, data: String) {
        emitters.forEach { emitter ->
            try {
                emitter.send(
                    SseEmitter.event()
                        .id(System.currentTimeMillis().toString())
                        .name(event)
                        .data(data)
                        .reconnectTime(5000)
                )
            } catch (e: IOException) {
                emitters.remove(emitter)
            }
        }
    }
}
```

### Event Broadcasting Service

```kotlin
// EventBroadcastService.kt
import org.springframework.stereotype.Service
import org.springframework.web.servlet.mvc.method.annotation.SseEmitter
import java.io.IOException
import java.util.concurrent.CopyOnWriteArrayList

@Service
class EventBroadcastService {
    
    private val emitters = CopyOnWriteArrayList<SseEmitter>()
    
    fun addEmitter(emitter: SseEmitter) {
        emitters.add(emitter)
        
        emitter.onCompletion { emitters.remove(emitter) }
        emitter.onTimeout { emitters.remove(emitter) }
        emitter.onError { emitters.remove(emitter) }
    }
    
    fun broadcast(event: String, data: Any) {
        val failedEmitters = mutableListOf<SseEmitter>()
        
        emitters.forEach { emitter ->
            try {
                emitter.send(
                    SseEmitter.event()
                        .id(System.currentTimeMillis().toString())
                        .name(event)
                        .data(data)
                        .reconnectTime(5000)
                )
            } catch (e: IOException) {
                failedEmitters.add(emitter)
            }
        }
        
        emitters.removeAll(failedEmitters)
    }
    
    fun broadcastToUser(userId: String, event: String, data: Any) {
        // Implement user-specific broadcasting
    }
    
    fun getConnectedCount(): Int = emitters.size
}
```

### Multi-Tenant SSE

```kotlin
// MultiTenantSseController.kt
import org.springframework.http.MediaType
import org.springframework.web.bind.annotation.*
import org.springframework.web.servlet.mvc.method.annotation.SseEmitter
import java.util.concurrent.ConcurrentHashMap

@RestController
@RequestMapping("/api/sse")
class MultiTenantSseController(
    private val eventBroadcastService: EventBroadcastService
) {
    
    private val tenantEmitters = ConcurrentHashMap<String, MutableList<SseEmitter>>()
    
    @GetMapping("/subscribe")
    fun subscribe(
        @RequestHeader("X-Tenant-ID") tenantId: String
    ): SseEmitter {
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
    
    @PostMapping("/broadcast")
    fun broadcast(
        @RequestHeader("X-Tenant-ID") tenantId: String,
        @RequestBody event: EventPayload
    ) {
        tenantEmitters[tenantId]?.forEach { emitter ->
            try {
                emitter.send(
                    SseEmitter.event()
                        .id(System.currentTimeMillis().toString())
                        .name(event.type)
                        .data(event.data)
                )
            } catch (e: Exception) {
                tenantEmitters[tenantId]?.remove(emitter)
            }
        }
    }
}

data class EventPayload(
    val type: String,
    val data: Any
)
```

---

## Flutter SSE Client

### Basic SSE Connection

```dart
// sse_client.dart
import 'package:http/http.dart' as http;

class SseClient {
  final String url;
  final String? tenantId;
  final Function(String, String) onEvent;
  
  SseClient({
    required this.url,
    this.tenantId,
    required this.onEvent,
  });
  
  Future<void> connect() async {
    try {
      final headers = <String, String>{
        'Accept': 'text/event-stream',
        if (tenantId != null) 'X-Tenant-ID': tenantId!,
      };
      
      final request = http.Request('GET', Uri.parse(url))
        ..headers.addAll(headers);
      
      final response = await http.Client().send(request);
      
      if (response.statusCode == 200) {
        response.stream
            .transform(utf8.decoder)
            .transform(LineSplitter())
            .listen(
              (line) => _handleLine(line),
              onError: (error) => print('Error: $error'),
              onDone: () => print('Connection closed'),
            );
      }
    } catch (e) {
      print('Connection error: $e');
    }
  }
  
  void _handleLine(String line) {
    if (line.isEmpty) return;
    
    if (line.startsWith('event:')) {
      final eventType = line.substring(6).trim();
      print('Event type: $eventType');
    } else if (line.startsWith('data:')) {
      final data = line.substring(5).trim();
      onEvent(eventType, data);
    } else if (line.startsWith('id:')) {
      final id = line.substring(3).trim();
      print('Event ID: $id');
    } else if (line.startsWith('retry:')) {
      final retry = line.substring(6).trim();
      print('Retry interval: $retry');
    }
  }
}
```

### Reconnecting SSE Client

```dart
// reconnecting_sse_client.dart
import 'dart:async';

class ReconnectingSseClient {
  final String url;
  final Duration initialDelay;
  final int maxRetries;
  
  late SseClient _client;
  int _retryCount = 0;
  Timer? _reconnectTimer;
  
  ReconnectingSseClient({
    required this.url,
    this.initialDelay = const Duration(seconds: 1),
    this.maxRetries = 5,
  });
  
  Future<void> connect() async {
    try {
      _client = SseClient(
        url: url,
        onEvent: (eventType, data) {
          print('Event: $eventType - $data');
          _retryCount = 0;  // Reset retry count on successful message
        },
      );
      
      await _client.connect();
    } catch (e) {
      print('Connection failed: $e');
      _scheduleReconnect();
    }
  }
  
  void _scheduleReconnect() {
    if (_retryCount >= maxRetries) {
      print('Max retries reached');
      return;
    }
    
    _retryCount++;
    final delay = initialDelay * (1 << _retryCount.clamp(0, 4));
    
    print('Reconnecting in ${delay.inSeconds}s (attempt $_retryCount/$maxRetries)');
    
    _reconnectTimer = Timer(delay, () => connect());
  }
  
  void disconnect() {
    _reconnectTimer?.cancel();
  }
}
```

---

## Event Format

### Standard SSE Format

```
event: message
id: 1
data: {"type": "notification", "content": "Hello"}
retry: 5000

event: update
id: 2
data: {"status": "online"}

:comment
data: {"key": "value"}
```

### Kotlin Event Builder

```kotlin
// SseEventBuilder.kt
data class SseEvent(
    val id: String? = null,
    val event: String? = null,
    val data: String,
    val retry: Long? = null,
    val comment: String? = null
) {
    fun toSseFormat(): String {
        val sb = StringBuilder()
        
        id?.let { sb.append("id: $it\n") }
        event?.let { sb.append("event: $it\n") }
        retry?.let { sb.append("retry: $it\n") }
        comment?.let { sb.append(": $it\n") }
        
        sb.append("data: $data\n\n")
        
        return sb.toString()
    }
}

// Usage
val event = SseEvent(
    id = "123",
    event = "notification",
    data = """{"message": "Hello"}""",
    retry = 5000
)

emitter.send(event.toSseFormat())
```

---

## Use Cases

### Real-Time Notifications

```kotlin
// NotificationService.kt
@Service
class NotificationService(
    private val eventBroadcastService: EventBroadcastService
) {
    
    fun sendNotification(userId: String, message: String) {
        val notification = mapOf(
            "type" to "notification",
            "message" to message,
            "timestamp" to System.currentTimeMillis()
        )
        
        eventBroadcastService.broadcastToUser(userId, "notification", notification)
    }
}
```

### Live Feed Updates

```kotlin
// LiveFeedService.kt
@Service
class LiveFeedService(
    private val eventBroadcastService: EventBroadcastService
) {
    
    fun publishFeedItem(item: FeedItem) {
        val event = mapOf(
            "type" to "feed_item",
            "id" to item.id,
            "content" to item.content,
            "timestamp" to System.currentTimeMillis()
        )
        
        eventBroadcastService.broadcast("feed_update", event)
    }
}
```

### Progress Updates

```kotlin
// ProgressTracker.kt
@Service
class ProgressTracker(
    private val eventBroadcastService: EventBroadcastService
) {
    
    suspend fun trackProgress(taskId: String, totalSteps: Int) {
        repeat(totalSteps) { step ->
            val progress = mapOf(
                "taskId" to taskId,
                "step" to (step + 1),
                "total" to totalSteps,
                "percentage" to ((step + 1) * 100 / totalSteps)
            )
            
            eventBroadcastService.broadcast("progress", progress)
            delay(1000)
        }
    }
}
```

---

## Performance Optimization

### Connection Pooling

```kotlin
// SseConnectionPool.kt
@Service
class SseConnectionPool {
    
    private val emittersByTenant = ConcurrentHashMap<String, MutableList<SseEmitter>>()
    private val maxConnectionsPerTenant = 1000
    
    fun addEmitter(tenantId: String, emitter: SseEmitter): Boolean {
        val emitters = emittersByTenant.computeIfAbsent(tenantId) { mutableListOf() }
        
        if (emitters.size >= maxConnectionsPerTenant) {
            return false
        }
        
        emitters.add(emitter)
        return true
    }
    
    fun removeEmitter(tenantId: String, emitter: SseEmitter) {
        emittersByTenant[tenantId]?.remove(emitter)
    }
    
    fun getEmitterCount(tenantId: String): Int {
        return emittersByTenant[tenantId]?.size ?: 0
    }
}
```

### Message Batching

```kotlin
// BatchedSseEmitter.kt
import kotlinx.coroutines.*
import java.util.concurrent.LinkedBlockingQueue

class BatchedSseEmitter(
    private val emitter: SseEmitter,
    private val batchSize: Int = 10,
    private val batchTimeoutMs: Long = 1000
) {
    
    private val queue = LinkedBlockingQueue<SseEmitter.SseEventBuilder>()
    private val job = GlobalScope.launch {
        while (isActive) {
            val batch = mutableListOf<SseEmitter.SseEventBuilder>()
            queue.drainTo(batch, batchSize)
            
            if (batch.isNotEmpty()) {
                batch.forEach { event ->
                    try {
                        emitter.send(event)
                    } catch (e: IOException) {
                        // Handle error
                    }
                }
            }
            
            delay(batchTimeoutMs)
        }
    }
    
    fun send(event: SseEmitter.SseEventBuilder) {
        queue.offer(event)
    }
    
    fun shutdown() {
        job.cancel()
    }
}
```

---

## Best Practices

1. **Use for Server-to-Client Only**: SSE is unidirectional
2. **Implement Automatic Reconnection**: Handle connection drops
3. **Set Appropriate Timeouts**: Prevent hanging connections
4. **Monitor Connection Health**: Track active connections
5. **Implement Backpressure**: Handle slow clients
6. **Use Stateless Design**: Easy horizontal scaling
7. **Secure Connections**: Use HTTPS/TLS
8. **Batch Messages**: For high-throughput scenarios

---

## Related Guides

- [Protocol Comparison](./protocol-comparison.md)
- [WebSocket Patterns](./websocket-patterns.md)
- [Scaling & High Availability](./scaling-high-availability.md)
- [Security Patterns](./security-patterns.md)

---

**Last Updated**: November 2025
**Research Sources**:

- MDN Server-Sent Events Documentation
- Spring SseEmitter Documentation
- Baeldung SSE Guide
- W3C EventSource Specification
