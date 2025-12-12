# Real-Time Communication Package

A comprehensive Flutter package for real-time bidirectional communication supporting WebSocket, WebRTC, and Server-Sent Events (SSE).

## Features

### WebSocket Service

- ✅ Full-duplex bidirectional communication
- ✅ Automatic reconnection with exponential backoff
- ✅ Message queuing during disconnection
- ✅ Multi-tenant support
- ✅ Heartbeat to keep connection alive
- ✅ Request-response pattern with message IDs
- ✅ Connectivity monitoring

### WebRTC Service

- ✅ Peer-to-peer audio/video communication
- ✅ Data channels for low-latency messaging
- ✅ Screen sharing support
- ✅ ICE candidate handling
- ✅ Automatic stream management
- ✅ STUN/TURN server configuration

### SSE Service

- ✅ Server-sent events for unidirectional streaming
- ✅ Automatic reconnection with event ID tracking
- ✅ Multi-tenant support
- ✅ Stream parsing and event handling
- ✅ Connection state management

## Installation

Add to your `pubspec.yaml`:

```yaml
dependencies:
  real_time:
    path: ../core/real_time
```

## Quick Start

### WebSocket

```dart
import 'package:real_time/real_time.dart';

final ws = WebSocketService(
  url: 'wss://api.example.com/ws',
  tenantId: 'tenant-123',
  authToken: 'bearer-token',
);

await ws.connect();

ws.messageStream.listen((message) {
  print('Received: ${message.type}');
});

await ws.send(WebSocketMessage(
  type: 'chat:send',
  data: {'content': 'Hello!'},
));

await ws.disconnect();
```

### WebRTC

```dart
import 'package:real_time/real_time.dart';

final webrtc = WebRTCService();
await webrtc.initialize();

final localStream = await webrtc.getLocalStream(
  audio: true,
  video: true,
);

final offer = await webrtc.createOffer('peer-id');
// Send offer to signaling server

final answer = await webrtc.createAnswer('peer-id', offer);
// Send answer to signaling server

await webrtc.dispose();
```

### SSE

```dart
import 'package:real_time/real_time.dart';

final sse = SSEService(
  url: 'https://api.example.com/events',
  tenantId: 'tenant-123',
  authToken: 'bearer-token',
);

await sse.connect();

sse.eventStream.listen((event) {
  print('Event: ${event.event}');
  print('Data: ${event.data}');
});

await sse.disconnect();
```

## Services

### WebSocketService

Full-duplex bidirectional communication with automatic reconnection.

**Constructor:**

```dart
WebSocketService({
  required String url,
  String? tenantId,
  String? authToken,
  Duration reconnectDelay = const Duration(seconds: 3),
  int maxReconnectAttempts = 10,
  Logger? logger,
})
```

**Methods:**

- `Future<void> connect()` - Connect to WebSocket server
- `Future<void> disconnect()` - Disconnect from server
- `Future<void> send(WebSocketMessage message)` - Send message
- `Future<dynamic> sendAndWait(WebSocketMessage message, {Duration timeout})` - Send and wait for response
- `Future<void> subscribe(String channel)` - Subscribe to channel
- `Future<void> unsubscribe(String channel)` - Unsubscribe from channel
- `void dispose()` - Cleanup resources

**Streams:**

- `Stream<WebSocketState> stateStream` - Connection state changes
- `Stream<WebSocketMessage> messageStream` - Incoming messages
- `Stream<String> errorStream` - Errors

### WebRTCService

Peer-to-peer audio/video communication.

**Constructor:**

```dart
WebRTCService({
  Logger? logger,
  Map<String, RTCConfiguration>? iceServers,
})
```

**Methods:**

- `Future<void> initialize()` - Initialize WebRTC
- `Future<MediaStream> getLocalStream({bool audio, bool video})` - Get local media stream
- `Future<RTCSessionDescription> createOffer(String peerId)` - Create offer
- `Future<RTCSessionDescription> createAnswer(String peerId, RTCSessionDescription offer)` - Create answer
- `Future<void> setRemoteDescription(String peerId, RTCSessionDescription description)` - Set remote description
- `Future<void> addIceCandidate(String peerId, RTCIceCandidate candidate)` - Add ICE candidate
- `Future<RTCDataChannel> createDataChannel(String peerId, String label)` - Create data channel
- `Future<MediaStream> getScreenShare()` - Enable screen sharing
- `Future<void> stopScreenShare(MediaStream screenStream)` - Stop screen sharing
- `Future<void> closePeer(String peerId)` - Close peer connection
- `Future<void> dispose()` - Cleanup resources

**Streams:**

- `Stream<WebRTCState> stateStream` - Connection state changes
- `Stream<MediaStream> remoteStreamStream` - Remote media streams
- `Stream<String> errorStream` - Errors
- `Stream<RTCIceCandidate> iceCandidateStream` - ICE candidates
- `Stream<RTCSessionDescription> offerStream` - Offers

### SSEService

Server-sent events for unidirectional streaming.

**Constructor:**

```dart
SSEService({
  required String url,
  String? tenantId,
  String? authToken,
  Duration reconnectDelay = const Duration(seconds: 3),
  int maxReconnectAttempts = 10,
  Logger? logger,
})
```

**Methods:**

- `Future<void> connect()` - Connect to SSE endpoint
- `Future<void> disconnect()` - Disconnect from endpoint
- `void dispose()` - Cleanup resources

**Streams:**

- `Stream<SSEState> stateStream` - Connection state changes
- `Stream<SSEEvent> eventStream` - Incoming events
- `Stream<String> errorStream` - Errors

## Models

### WebSocketMessage

```dart
WebSocketMessage({
  required String type,
  required dynamic data,
  String? messageId,
  int? timestamp,
})
```

### SSEEvent

```dart
SSEEvent({
  required String id,
  required String event,
  required String data,
  int? retry,
})
```

## Multi-Tenant Support

All services support multi-tenant applications:

```dart
// WebSocket
final ws = WebSocketService(
  url: 'wss://api.example.com/ws',
  tenantId: 'tenant-123',  // Sent as X-Tenant-ID header
);

// SSE
final sse = SSEService(
  url: 'https://api.example.com/events',
  tenantId: 'tenant-123',  // Sent as X-Tenant-ID header
);
```

## Error Handling

All services provide error streams:

```dart
ws.errorStream.listen((error) {
  print('Error: $error');
});

webrtc.errorStream.listen((error) {
  print('Error: $error');
});

sse.errorStream.listen((error) {
  print('Error: $error');
});
```

## Connection States

### WebSocket

- `disconnected` - Not connected
- `connecting` - Attempting to connect
- `connected` - Successfully connected
- `reconnecting` - Attempting to reconnect
- `error` - Connection error

### WebRTC

- `idle` - Not initialized
- `connecting` - Attempting to connect
- `connected` - Successfully connected
- `disconnected` - Connection closed
- `failed` - Connection failed

### SSE

- `disconnected` - Not connected
- `connecting` - Attempting to connect
- `connected` - Successfully connected
- `reconnecting` - Attempting to reconnect
- `error` - Connection error

## Testing

### Unit Tests

```dart
test('WebSocket sends message', () async {
  final ws = WebSocketService(url: 'wss://test.example.com/ws');
  // Test implementation
});
```

### Widget Tests

```dart
testWidgets('Chat displays messages', (tester) async {
  await tester.pumpWidget(
    MaterialApp(
      home: ChatScreen(
        channelId: 'test',
        userId: 'user-1',
        userName: 'Test',
        webSocketService: mockWs,
      ),
    ),
  );
  
  expect(find.byType(ChatScreen), findsOneWidget);
});
```

## Performance Tips

### WebSocket

- Use message queuing for offline scenarios
- Implement heartbeat to detect stale connections
- Use compression for large payloads
- Limit message rate with rate limiting

### WebRTC

- Use adaptive bitrate for video
- Implement bandwidth estimation
- Use data channels for low-latency messaging
- Monitor connection quality metrics

### SSE

- Use event IDs for resume on reconnect
- Implement exponential backoff for reconnection
- Use compression for large payloads
- Monitor connection state

## Security

- Use WSS (WebSocket Secure) for WebSocket in production
- Use HTTPS for SSE in production
- Include authentication tokens in headers
- Validate tenant context on server
- Implement rate limiting
- Use DTLS-SRTP for WebRTC media encryption

## Examples

See the feature packages for complete examples:

- `packages/features/real_time_chat/` - Chat application
- `packages/features/real_time_video/` - Video call application
- `packages/features/real_time_feed/` - Live feed application

## License

MIT
