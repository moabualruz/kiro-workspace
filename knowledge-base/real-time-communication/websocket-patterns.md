# WebSocket Patterns and Best Practices

This guide covers WebSocket implementation patterns, STOMP protocol, multi-tenant routing, connection lifecycle management, and scaling strategies for Spring Boot and Flutter applications.

## WebSocket Fundamentals

### What is WebSocket?

WebSocket is a protocol that provides full-duplex communication over a single TCP connection. It starts as an HTTP upgrade request and then switches to the WebSocket protocol.

**Key Characteristics**:

- Persistent bidirectional connection
- Low latency (50-200ms typical)
- Text or binary frames
- Stateful (requires sticky sessions for scaling)
- Built-in ping/pong for keep-alive

### Connection Lifecycle

```
1. Client initiates HTTP upgrade request
   GET /ws HTTP/1.1
   Upgrade: websocket
   Connection: Upgrade
   Sec-WebSocket-Key: ...

2. Server accepts upgrade
   HTTP/1.1 101 Switching Protocols
   Upgrade: websocket
   Connection: Upgrade

3. Bidirectional communication
   Client ←→ Server (frames)

4. Connection close
   Client or Server sends close frame
   Connection terminated
```

---

## STOMP Protocol

### What is STOMP?

STOMP (Simple Text Oriented Messaging Protocol) is a text-based protocol that runs on top of WebSocket, providing a messaging abstraction layer.

**STOMP Advantages**:

- Text-based (easy to debug)
- Publish-subscribe model
- Message acknowledgment
- Transaction support
- Standardized message format

### STOMP Frame Structure

```
COMMAND
header1:value1
header2:value2

Body
^@
```

### Common STOMP Commands

| Command | Direction | Purpose |
|---------|-----------|---------|
| CONNECT | Client→Server | Establish connection |
| CONNECTED | Server→Client | Confirm connection |
| SEND | Client→Server | Send message to destination |
| MESSAGE | Server→Client | Deliver message |
| SUBSCRIBE | Client→Server | Subscribe to destination |
| UNSUBSCRIBE | Client→Server | Unsubscribe from destination |
| BEGIN | Client→Server | Start transaction |
| COMMIT | Client→Server | Commit transaction |
| ABORT | Client→Server | Abort transaction |
| DISCONNECT | Client→Server | Close connection |
| RECEIPT | Server→Client | Acknowledge receipt |
| ERROR | Server→Client | Error notification |

---

## Spring Boot WebSocket Implementation

### Configuration

```kotlin
// WebSocketConfig.kt
import org.springframework.context.annotation.Configuration
import org.springframework.messaging.simp.config.MessageBrokerRegistry
import org.springframework.web.socket.config.annotation.EnableWebSocketMessageBroker
import org.springframework.web.socket.config.annotation.StompEndpointRegistry
import org.springframework.web.socket.config.annotation.WebSocketMessageBrokerConfigurer

@Configuration
@EnableWebSocketMessageBroker
class WebSocketConfig : WebSocketMessageBrokerConfigurer {
    
    override fun configureMessageBroker(config: MessageBrokerRegistry) {
        // Enable in-memory message broker for /topic and /queue destinations
        config.enableSimpleBroker("/topic", "/queue")
        
        // Set application destination prefix
        config.setApplicationDestinationPrefixes("/app")
    }
    
    override fun registerStompEndpoints(registry: StompEndpointRegistry) {
        // Register WebSocket endpoint
        registry.addEndpoint("/ws")
            .setAllowedOrigins("*")
            .withSockJS()  // Fallback for browsers without WebSocket support
    }
}
```

### STOMP Controller

```kotlin
// ChatController.kt
import org.springframework.messaging.handler.annotation.MessageMapping
import org.springframework.messaging.handler.annotation.SendTo
import org.springframework.messaging.handler.annotation.Payload
import org.springframework.messaging.simp.SimpMessageHeaderAccessor
import org.springframework.stereotype.Controller

@Controller
class ChatController {
    
    @MessageMapping("/chat.sendMessage")
    @SendTo("/topic/public")
    fun sendMessage(
        @Payload message: ChatMessage,
        headerAccessor: SimpMessageHeaderAccessor
    ): ChatMessage {
        val username = headerAccessor.getSessionAttributes()?.get("username") as? String
        message.sender = username
        message.timestamp = System.currentTimeMillis()
        return message
    }
    
    @MessageMapping("/chat.addUser")
    @SendTo("/topic/public")
    fun addUser(
        @Payload message: ChatMessage,
        headerAccessor: SimpMessageHeaderAccessor
    ): ChatMessage {
        val sessionId = headerAccessor.sessionId
        headerAccessor.getSessionAttributes()?.put("username", message.sender)
        message.type = "JOIN"
        message.timestamp = System.currentTimeMillis()
        return message
    }
}

data class ChatMessage(
    var type: String = "CHAT",
    var sender: String? = null,
    var content: String? = null,
    var timestamp: Long = 0
)
```

### Event Listeners

```kotlin
// WebSocketEventListener.kt
import org.springframework.context.event.EventListener
import org.springframework.messaging.simp.SimpMessagingTemplate
import org.springframework.stereotype.Component
import org.springframework.web.socket.messaging.SessionConnectEvent
import org.springframework.web.socket.messaging.SessionDisconnectEvent

@Component
class WebSocketEventListener(
    private val messagingTemplate: SimpMessagingTemplate
) {
    
    @EventListener
    fun handleWebSocketConnectListener(event: SessionConnectEvent) {
        val sessionId = event.message.headers["simpSessionId"] as? String
        println("User connected: $sessionId")
    }
    
    @EventListener
    fun handleWebSocketDisconnectListener(event: SessionDisconnectEvent) {
        val sessionId = event.sessionId
        val username = event.user?.name
        
        val message = ChatMessage(
            type = "LEAVE",
            sender = username,
            timestamp = System.currentTimeMillis()
        )
        
        messagingTemplate.convertAndSend("/topic/public", message)
    }
}
```

---

## Multi-Tenant WebSocket Routing

### Tenant Context Propagation

```kotlin
// TenantWebSocketInterceptor.kt
import org.springframework.messaging.Message
import org.springframework.messaging.MessageChannel
import org.springframework.messaging.simp.stomp.StompCommand
import org.springframework.messaging.simp.stomp.StompHeaderAccessor
import org.springframework.messaging.support.ChannelInterceptor
import org.springframework.stereotype.Component

@Component
class TenantWebSocketInterceptor : ChannelInterceptor {
    
    override fun preSend(message: Message<*>, channel: MessageChannel): Message<*>? {
        val accessor = StompHeaderAccessor.wrap(message)
        
        if (accessor.command == StompCommand.CONNECT) {
            // Extract tenant ID from headers or JWT
            val tenantId = accessor.getFirstNativeHeader("X-Tenant-ID")
                ?: extractTenantFromJwt(accessor.getFirstNativeHeader("Authorization"))
            
            // Store in session attributes
            accessor.sessionAttributes?.put("tenantId", tenantId)
        }
        
        return message
    }
    
    private fun extractTenantFromJwt(authHeader: String?): String {
        // Parse JWT and extract tenant ID
        return "default-tenant"
    }
}
```

### Tenant-Aware Message Routing

```kotlin
// TenantAwareChatController.kt
import org.springframework.messaging.handler.annotation.MessageMapping
import org.springframework.messaging.handler.annotation.SendTo
import org.springframework.messaging.simp.SimpMessageHeaderAccessor
import org.springframework.stereotype.Controller

@Controller
class TenantAwareChatController {
    
    @MessageMapping("/chat.sendMessage")
    fun sendMessage(
        @Payload message: ChatMessage,
        headerAccessor: SimpMessageHeaderAccessor
    ) {
        val tenantId = headerAccessor.getSessionAttributes()?.get("tenantId") as? String
        val username = headerAccessor.getSessionAttributes()?.get("username") as? String
        
        message.sender = username
        message.tenantId = tenantId
        message.timestamp = System.currentTimeMillis()
        
        // Send to tenant-specific topic
        val destination = "/topic/tenant/$tenantId/chat"
        messagingTemplate.convertAndSend(destination, message)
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

## Flutter WebSocket Client

### Basic WebSocket Connection

```dart
// websocket_service.dart
import 'package:web_socket_channel/web_socket_channel.dart';
import 'package:web_socket_channel/status.dart' as status;
import 'dart:convert';

class WebSocketService {
  late WebSocketChannel _channel;
  final String _url;
  final String _tenantId;
  
  WebSocketService({
    required String url,
    required String tenantId,
  })  : _url = url,
        _tenantId = tenantId;
  
  Future<void> connect({required String token}) async {
    try {
      _channel = WebSocketChannel.connect(
        Uri.parse(_url),
        headers: {
          'Authorization': 'Bearer $token',
          'X-Tenant-ID': _tenantId,
        },
      );
      
      // Listen for messages
      _channel.stream.listen(
        (message) => _handleMessage(message),
        onError: (error) => _handleError(error),
        onDone: () => _handleDone(),
      );
    } catch (e) {
      print('WebSocket connection error: $e');
      rethrow;
    }
  }
  
  void sendMessage(String destination, Map<String, dynamic> payload) {
    final message = {
      'destination': destination,
      'payload': payload,
    };
    _channel.sink.add(jsonEncode(message));
  }
  
  void _handleMessage(dynamic message) {
    final decoded = jsonDecode(message);
    print('Received: $decoded');
  }
  
  void _handleError(dynamic error) {
    print('WebSocket error: $error');
  }
  
  void _handleDone() {
    print('WebSocket connection closed');
  }
  
  void disconnect() {
    _channel.sink.close(status.goingAway);
  }
}
```

### STOMP Client for Flutter

```dart
// stomp_client.dart
import 'package:web_socket_channel/web_socket_channel.dart';
import 'dart:convert';

class StompClient {
  late WebSocketChannel _channel;
  final String _url;
  final Map<String, Function> _subscriptions = {};
  int _messageId = 0;
  
  StompClient({required String url}) : _url = url;
  
  Future<void> connect({required String token}) async {
    _channel = WebSocketChannel.connect(Uri.parse(_url));
    
    // Send CONNECT frame
    final connectFrame = _buildFrame('CONNECT', {
      'accept-version': '1.0,1.1,1.2',
      'Authorization': 'Bearer $token',
    });
    
    _channel.sink.add(connectFrame);
    
    // Listen for messages
    _channel.stream.listen(
      (message) => _handleFrame(message),
      onError: (error) => print('Error: $error'),
      onDone: () => print('Connection closed'),
    );
  }
  
  void subscribe(String destination, Function onMessage) {
    _subscriptions[destination] = onMessage;
    
    final subscribeFrame = _buildFrame('SUBSCRIBE', {
      'id': 'sub-${++_messageId}',
      'destination': destination,
    });
    
    _channel.sink.add(subscribeFrame);
  }
  
  void send(String destination, Map<String, dynamic> body) {
    final sendFrame = _buildFrame('SEND', {
      'destination': destination,
      'content-type': 'application/json',
    }, jsonEncode(body));
    
    _channel.sink.add(sendFrame);
  }
  
  void _handleFrame(String frame) {
    final lines = frame.split('\n');
    final command = lines[0];
    
    if (command == 'MESSAGE') {
      final destination = _getHeaderValue(lines, 'destination');
      final body = lines.sublist(lines.length - 2).join('\n').trim();
      
      if (_subscriptions.containsKey(destination)) {
        _subscriptions[destination]!(jsonDecode(body));
      }
    }
  }
  
  String _buildFrame(String command, Map<String, String> headers, [String? body]) {
    final frame = StringBuffer('$command\n');
    headers.forEach((key, value) {
      frame.write('$key:$value\n');
    });
    frame.write('\n');
    if (body != null) {
      frame.write(body);
    }
    frame.write('\u0000');
    return frame.toString();
  }
  
  String _getHeaderValue(List<String> lines, String headerName) {
    for (final line in lines) {
      if (line.startsWith('$headerName:')) {
        return line.substring(headerName.length + 1);
      }
    }
    return '';
  }
  
  void disconnect() {
    _channel.sink.close();
  }
}
```

---

## Connection Lifecycle Management

### Reconnection Strategy

```kotlin
// ReconnectingWebSocketClient.kt
import kotlinx.coroutines.*
import java.util.concurrent.atomic.AtomicBoolean

class ReconnectingWebSocketClient(
    private val url: String,
    private val maxRetries: Int = 5,
    private val initialDelayMs: Long = 1000
) {
    private var job: Job? = null
    private val isConnected = AtomicBoolean(false)
    private var retryCount = 0
    
    suspend fun connect() {
        job = coroutineScope {
            launch {
                while (isActive && retryCount < maxRetries) {
                    try {
                        performConnection()
                        retryCount = 0
                        isConnected.set(true)
                    } catch (e: Exception) {
                        retryCount++
                        val delayMs = initialDelayMs * (1L shl retryCount.coerceAtMost(4))
                        println("Connection failed, retrying in ${delayMs}ms (attempt $retryCount/$maxRetries)")
                        delay(delayMs)
                    }
                }
            }
        }
    }
    
    private suspend fun performConnection() {
        // Actual connection logic
    }
    
    fun disconnect() {
        job?.cancel()
        isConnected.set(false)
    }
}
```

### Dart Reconnection

```dart
// reconnecting_websocket.dart
import 'package:web_socket_channel/web_socket_channel.dart';
import 'dart:async';

class ReconnectingWebSocket {
  final String url;
  final Duration initialDelay;
  final int maxRetries;
  
  late WebSocketChannel _channel;
  int _retryCount = 0;
  Timer? _reconnectTimer;
  
  ReconnectingWebSocket({
    required this.url,
    this.initialDelay = const Duration(seconds: 1),
    this.maxRetries = 5,
  });
  
  Future<void> connect() async {
    try {
      _channel = WebSocketChannel.connect(Uri.parse(url));
      _retryCount = 0;
      
      _channel.stream.listen(
        (message) => print('Message: $message'),
        onError: (error) {
          print('Error: $error');
          _scheduleReconnect();
        },
        onDone: () {
          print('Connection closed');
          _scheduleReconnect();
        },
      );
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
  
  void send(String message) {
    _channel.sink.add(message);
  }
  
  void disconnect() {
    _reconnectTimer?.cancel();
    _channel.sink.close();
  }
}
```

---

## Error Handling

### Server-Side Error Handling

```kotlin
// WebSocketErrorHandler.kt
import org.springframework.messaging.handler.annotation.MessageExceptionHandler
import org.springframework.messaging.simp.SimpMessagingTemplate
import org.springframework.stereotype.Controller

@Controller
class WebSocketErrorHandler(
    private val messagingTemplate: SimpMessagingTemplate
) {
    
    @MessageExceptionHandler
    fun handleException(exception: Exception, headerAccessor: SimpMessageHeaderAccessor) {
        val sessionId = headerAccessor.sessionId
        val errorMessage = ErrorMessage(
            error = exception.message ?: "Unknown error",
            timestamp = System.currentTimeMillis()
        )
        
        messagingTemplate.convertAndSendToUser(
            sessionId,
            "/queue/errors",
            errorMessage
        )
    }
}

data class ErrorMessage(
    val error: String,
    val timestamp: Long
)
```

### Client-Side Error Handling

```dart
// error_handler.dart
class WebSocketErrorHandler {
  static void handleError(dynamic error, String context) {
    print('WebSocket error in $context: $error');
    
    if (error is WebSocketChannelException) {
      print('Channel error: ${error.message}');
    } else if (error is TimeoutException) {
      print('Connection timeout');
    } else {
      print('Unknown error: $error');
    }
  }
}
```

---

## Best Practices

1. **Use STOMP for Messaging**: Provides standardized message format and acknowledgment
2. **Implement Reconnection**: Handle network interruptions gracefully
3. **Propagate Tenant Context**: Include tenant ID in all messages
4. **Secure Connections**: Use WSS (WebSocket Secure) with TLS
5. **Implement Heartbeat**: Use ping/pong to detect stale connections
6. **Handle Backpressure**: Implement flow control for high-volume scenarios
7. **Monitor Connections**: Track connection metrics and errors
8. **Clean Up Resources**: Properly close connections on disconnect

---

## Related Guides

- [Protocol Comparison](./protocol-comparison.md)
- [Multi-Tenant Real-Time](./multi-tenant-real-time.md)
- [Scaling & High Availability](./scaling-high-availability.md)
- [Security Patterns](./security-patterns.md)
- [Observability & Metrics](./observability-metrics.md)

---

**Last Updated**: November 2025
**Research Sources**:

- Spring WebSocket Documentation
- STOMP Protocol Specification
- WebSocket.org Best Practices
- Ably WebSocket Guides
