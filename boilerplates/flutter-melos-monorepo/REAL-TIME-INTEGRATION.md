# Real-Time Communication Integration Guide

This guide documents the real-time communication support in the Flutter Melos monorepo, including WebSocket, WebRTC, and SSE implementations.

## Overview

The real-time communication package provides three main services:

1. **WebSocketService**: Full-duplex bidirectional communication with automatic reconnection
2. **WebRTCService**: Peer-to-peer audio/video communication with data channels
3. **SSEService**: Server-sent events for unidirectional server-to-client streaming

## Architecture

```
packages/core/real_time/
├── lib/src/services/
│   ├── websocket_service.dart    # WebSocket with reconnection
│   ├── webrtc_service.dart       # WebRTC peer connections
│   └── sse_service.dart          # Server-sent events
└── pubspec.yaml

packages/features/
├── real_time_chat/               # Chat UI using WebSocket
├── real_time_video/              # Video call UI using WebRTC
└── real_time_feed/               # Live feed UI using SSE
```

## WebSocket Service

### Features

- Automatic reconnection with exponential backoff
- Message queuing during disconnection
- Multi-tenant support via headers
- Heartbeat to keep connection alive
- Request-response pattern with message IDs
- Connectivity monitoring

### Usage

```dart
import 'package:real_time/real_time.dart';

// Initialize
final ws = WebSocketService(
  url: 'wss://api.example.com/ws',
  tenantId: 'tenant-123',
  authToken: 'bearer-token',
  reconnectDelay: Duration(seconds: 3),
  maxReconnectAttempts: 10,
);

// Connect
await ws.connect();

// Listen for state changes
ws.stateStream.listen((state) {
  print('Connection state: $state');
});

// Listen for messages
ws.messageStream.listen((message) {
  print('Received: ${message.type}');
  print('Data: ${message.data}');
});

// Send message
await ws.send(WebSocketMessage(
  type: 'chat:send',
  data: {
    'channelId': 'channel-1',
    'content': 'Hello!',
  },
));

// Send and wait for response
final response = await ws.sendAndWait(
  WebSocketMessage(
    type: 'user:get',
    data: {'userId': 'user-1'},
  ),
  timeout: Duration(seconds: 30),
);

// Subscribe to channel
await ws.subscribe('chat:channel-1');

// Unsubscribe from channel
await ws.unsubscribe('chat:channel-1');

// Disconnect
await ws.disconnect();

// Cleanup
ws.dispose();
```

### Message Format

```dart
WebSocketMessage(
  type: 'message:type',           // Required: message type
  data: {'key': 'value'},         // Required: message payload
  messageId: 'msg-123',           // Optional: for request-response
  timestamp: 1234567890,          // Optional: server timestamp
)
```

### Connection States

- `disconnected`: Not connected
- `connecting`: Attempting to connect
- `connected`: Successfully connected
- `reconnecting`: Attempting to reconnect after failure
- `error`: Connection error

### Multi-Tenant Support

The WebSocket service automatically includes tenant context in headers:

```dart
final ws = WebSocketService(
  url: 'wss://api.example.com/ws',
  tenantId: 'tenant-123',  // Sent as X-Tenant-ID header
  authToken: 'token',      // Sent as Authorization header
);
```

## WebRTC Service

### Features

- Peer-to-peer audio/video communication
- Data channels for low-latency messaging
- Screen sharing support
- ICE candidate handling
- Automatic stream management
- STUN/TURN server configuration

### Usage

```dart
import 'package:real_time/real_time.dart';
import 'package:flutter_webrtc/flutter_webrtc.dart';

// Initialize
final webrtc = WebRTCService();
await webrtc.initialize();

// Listen for state changes
webrtc.stateStream.listen((state) {
  print('WebRTC state: $state');
});

// Get local media stream
final localStream = await webrtc.getLocalStream(
  audio: true,
  video: true,
);

// Create offer
final offer = await webrtc.createOffer('peer-id');

// Create answer
final answer = await webrtc.createAnswer('peer-id', offer);

// Set remote description
await webrtc.setRemoteDescription('peer-id', answer);

// Add ICE candidate
await webrtc.addIceCandidate('peer-id', iceCandidate);

// Listen for ICE candidates
webrtc.iceCandidateStream.listen((candidate) {
  // Send to signaling server
});

// Create data channel
final dataChannel = await webrtc.createDataChannel('peer-id', 'chat');

// Enable screen sharing
final screenStream = await webrtc.getScreenShare();

// Stop screen sharing
await webrtc.stopScreenShare(screenStream);

// Close peer connection
await webrtc.closePeer('peer-id');

// Cleanup
await webrtc.dispose();
```

### WebRTC States

- `idle`: Not initialized
- `connecting`: Attempting to connect
- `connected`: Successfully connected
- `disconnected`: Connection closed
- `failed`: Connection failed

### Signaling Flow

1. Caller creates offer: `createOffer(peerId)`
2. Caller sends offer to signaling server
3. Callee receives offer and creates answer: `createAnswer(peerId, offer)`
4. Callee sends answer to signaling server
5. Both sides exchange ICE candidates
6. Connection established

## SSE Service

### Features

- Automatic reconnection with exponential backoff
- Event ID tracking for resume on reconnect
- Multi-tenant support via headers
- Stream parsing and event handling
- Connection state management

### Usage

```dart
import 'package:real_time/real_time.dart';

// Initialize
final sse = SSEService(
  url: 'https://api.example.com/events',
  tenantId: 'tenant-123',
  authToken: 'bearer-token',
  reconnectDelay: Duration(seconds: 3),
  maxReconnectAttempts: 10,
);

// Connect
await sse.connect();

// Listen for state changes
sse.stateStream.listen((state) {
  print('SSE state: $state');
});

// Listen for events
sse.eventStream.listen((event) {
  print('Event ID: ${event.id}');
  print('Event type: ${event.event}');
  print('Data: ${event.data}');
  
  // Parse JSON data
  final json = event.toJson();
  print('Parsed: $json');
});

// Listen for errors
sse.errorStream.listen((error) {
  print('Error: $error');
});

// Disconnect
await sse.disconnect();

// Cleanup
sse.dispose();
```

### Event Format

SSE events follow the standard format:

```
id: event-123
event: feed:update
data: {"title": "Update", "content": "New content"}

```

### SSE States

- `disconnected`: Not connected
- `connecting`: Attempting to connect
- `connected`: Successfully connected
- `reconnecting`: Attempting to reconnect
- `error`: Connection error

### Automatic Reconnection

SSE automatically reconnects on failure using the last event ID:

```
Last-Event-ID: event-123
```

This allows the server to resume sending events from where it left off.

## Feature Packages

### Real-Time Chat

Chat application using WebSocket for bidirectional messaging.

```dart
import 'package:real_time_chat/real_time_chat.dart';

ChatScreen(
  channelId: 'channel-1',
  userId: 'user-1',
  userName: 'John Doe',
  webSocketService: webSocketService,
)
```

Features:

- Send and receive messages
- User identification
- Timestamp display
- Message queuing during disconnection
- Error handling

### Real-Time Video

Video call application using WebRTC for peer-to-peer communication.

```dart
import 'package:real_time_video/real_time_video.dart';

VideoCallScreen(
  callId: 'call-1',
  userId: 'user-1',
  webrtcService: webrtcService,
  webSocketService: webSocketService,
)
```

Features:

- Audio/video streaming
- Picture-in-picture local video
- Mute/unmute audio
- Enable/disable video
- Screen sharing
- Call controls

### Real-Time Feed

Live feed application using SSE for server-sent events.

```dart
import 'package:real_time_feed/real_time_feed.dart';

LiveFeedScreen(
  feedId: 'feed-1',
  sseService: sseService,
)
```

Features:

- Real-time feed updates
- Image support
- Category tags
- Relative timestamps
- Connection status indicator
- Pull-to-refresh

## Multi-Tenant Considerations

### WebSocket

Include tenant ID in headers:

```dart
final ws = WebSocketService(
  url: 'wss://api.example.com/ws',
  tenantId: 'tenant-123',  // Sent as X-Tenant-ID
);
```

Subscribe to tenant-specific channels:

```dart
await ws.subscribe('chat:tenant-123:channel-1');
```

### WebRTC

Include tenant context in signaling messages:

```dart
await ws.send(WebSocketMessage(
  type: 'call:offer',
  data: {
    'tenantId': 'tenant-123',
    'callId': 'call-1',
    'sdp': offer.sdp,
  },
));
```

### SSE

Include tenant ID in headers:

```dart
final sse = SSEService(
  url: 'https://api.example.com/events',
  tenantId: 'tenant-123',  // Sent as X-Tenant-ID
);
```

## Error Handling

All services provide error streams:

```dart
// WebSocket errors
ws.errorStream.listen((error) {
  print('WebSocket error: $error');
});

// WebRTC errors
webrtc.errorStream.listen((error) {
  print('WebRTC error: $error');
});

// SSE errors
sse.errorStream.listen((error) {
  print('SSE error: $error');
});
```

## Connectivity Monitoring

WebSocket automatically monitors connectivity:

```dart
// Automatically disconnects when offline
// Automatically reconnects when online
```

## Testing

### Unit Tests

```dart
test('WebSocket sends message', () async {
  final ws = WebSocketService(url: 'wss://test.example.com/ws');
  
  // Mock the channel
  // Verify send was called
});
```

### Widget Tests

```dart
testWidgets('ChatScreen displays messages', (tester) async {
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

## Performance Considerations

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

### WebSocket

- Use WSS (WebSocket Secure) for production
- Include authentication token in headers
- Validate tenant context on server
- Implement rate limiting

### WebRTC

- Use DTLS-SRTP for media encryption
- Validate peer identity
- Use secure signaling channel (WSS)
- Implement ICE candidate filtering

### SSE

- Use HTTPS for production
- Include authentication token in headers
- Validate tenant context on server
- Implement rate limiting

## Troubleshooting

### WebSocket Connection Issues

1. Check URL is correct (wss:// for secure)
2. Verify authentication token is valid
3. Check tenant ID is correct
4. Monitor reconnection attempts
5. Check network connectivity

### WebRTC Connection Issues

1. Verify STUN/TURN servers are accessible
2. Check ICE candidates are being exchanged
3. Verify signaling channel is working
4. Monitor connection state changes
5. Check browser/device permissions

### SSE Connection Issues

1. Check URL is correct (https://)
2. Verify authentication token is valid
3. Check tenant ID is correct
4. Monitor reconnection attempts
5. Check network connectivity

## Examples

See the feature packages for complete examples:

- `packages/features/real_time_chat/` - Chat application
- `packages/features/real_time_video/` - Video call application
- `packages/features/real_time_feed/` - Live feed application

## References

- [WebSocket RFC 6455](https://tools.ietf.org/html/rfc6455)
- [WebRTC Specification](https://w3c.github.io/webrtc-pc/)
- [Server-Sent Events](https://html.spec.whatwg.org/multipage/server-sent-events.html)
- [flutter_webrtc Documentation](https://pub.dev/packages/flutter_webrtc)
- [web_socket_channel Documentation](https://pub.dev/packages/web_socket_channel)
