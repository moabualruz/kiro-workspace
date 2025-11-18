# WebRTC Patterns and Best Practices

This guide covers WebRTC implementation patterns for peer-to-peer audio/video communication, data channels, signaling server patterns, and SFU (Selective Forwarding Unit) architectures.

## WebRTC Fundamentals

### What is WebRTC?

WebRTC (Web Real-Time Communication) is a peer-to-peer protocol for audio, video, and arbitrary data transmission. It uses UDP for low-latency communication and includes built-in NAT traversal.

**Key Characteristics**:

- Peer-to-peer communication (direct connection)
- UDP-based (lower latency than TCP)
- Media optimization (audio/video codecs)
- Requires signaling server (separate from media)
- NAT traversal (STUN/TURN servers)
- Very low latency (20-50ms typical)

### WebRTC Architecture

```
Client A                    Signaling Server                    Client B
  │                              │                                │
  ├─ STUN Request ──────────────>│                                │
  │                              │                                │
  │<─ STUN Response ─────────────┤                                │
  │                              │                                │
  │                              │<─ Signaling (SDP Offer) ───────┤
  │                              │                                │
  │<─ Signaling (SDP Answer) ────┤                                │
  │                              │                                │
  ├─────────── ICE Candidates ──>│                                │
  │                              │                                │
  │                              ├─ ICE Candidates ──────────────>│
  │                              │                                │
  │<─────────── WebRTC P2P ──────────────────────────────────────>│
  │                              │                                │
  │<─────────── Media Stream ────────────────────────────────────>│
```

---

## Signaling Patterns

### Signaling Server Implementation

```kotlin
// SignalingController.kt
import org.springframework.messaging.handler.annotation.MessageMapping
import org.springframework.messaging.handler.annotation.SendTo
import org.springframework.messaging.simp.SimpMessagingTemplate
import org.springframework.stereotype.Controller

@Controller
class SignalingController(
    private val messagingTemplate: SimpMessagingTemplate
) {
    
    @MessageMapping("/signal.offer")
    fun handleOffer(offer: SignalingMessage) {
        // Forward SDP offer to peer
        messagingTemplate.convertAndSend(
            "/topic/signal/${offer.peerId}",
            offer
        )
    }
    
    @MessageMapping("/signal.answer")
    fun handleAnswer(answer: SignalingMessage) {
        // Forward SDP answer to peer
        messagingTemplate.convertAndSend(
            "/topic/signal/${answer.peerId}",
            answer
        )
    }
    
    @MessageMapping("/signal.ice-candidate")
    fun handleIceCandidate(candidate: IceCandidateMessage) {
        // Forward ICE candidate to peer
        messagingTemplate.convertAndSend(
            "/topic/signal/${candidate.peerId}",
            candidate
        )
    }
}

data class SignalingMessage(
    val type: String,  // "offer" or "answer"
    val peerId: String,
    val sdp: String,
    val timestamp: Long = System.currentTimeMillis()
)

data class IceCandidateMessage(
    val peerId: String,
    val candidate: String,
    val sdpMLineIndex: Int,
    val sdpMid: String?,
    val timestamp: Long = System.currentTimeMillis()
)
```

### Signaling with Spring WebSocket

```kotlin
// WebRtcSignalingConfig.kt
import org.springframework.context.annotation.Configuration
import org.springframework.messaging.simp.config.MessageBrokerRegistry
import org.springframework.web.socket.config.annotation.EnableWebSocketMessageBroker
import org.springframework.web.socket.config.annotation.StompEndpointRegistry
import org.springframework.web.socket.config.annotation.WebSocketMessageBrokerConfigurer

@Configuration
@EnableWebSocketMessageBroker
class WebRtcSignalingConfig : WebSocketMessageBrokerConfigurer {
    
    override fun configureMessageBroker(config: MessageBrokerRegistry) {
        config.enableSimpleBroker("/topic", "/queue")
        config.setApplicationDestinationPrefixes("/app")
    }
    
    override fun registerStompEndpoints(registry: StompEndpointRegistry) {
        registry.addEndpoint("/webrtc-signal")
            .setAllowedOrigins("*")
            .withSockJS()
    }
}
```

---

## STUN and TURN Servers

### STUN Server Configuration

STUN (Session Traversal Utilities for NAT) helps clients discover their public IP address and port.

```kotlin
// StunConfiguration.kt
data class StunConfiguration(
    val urls: List<String> = listOf(
        "stun:stun.l.google.com:19302",
        "stun:stun1.l.google.com:19302",
        "stun:stun2.l.google.com:19302",
        "stun:stun3.l.google.com:19302",
        "stun:stun4.l.google.com:19302"
    )
)
```

### TURN Server Configuration

TURN (Traversal Using Relays around NAT) relays media when direct P2P connection fails.

```kotlin
// TurnConfiguration.kt
data class TurnConfiguration(
    val urls: List<String> = listOf(
        "turn:turnserver.example.com:3478",
        "turn:turnserver.example.com:3478?transport=tcp"
    ),
    val username: String = "user",
    val credential: String = "password"
)

// IceServerProvider.kt
@Component
class IceServerProvider {
    
    fun getIceServers(): List<Map<String, Any>> {
        return listOf(
            mapOf(
                "urls" to listOf(
                    "stun:stun.l.google.com:19302",
                    "stun:stun1.l.google.com:19302"
                )
            ),
            mapOf(
                "urls" to listOf("turn:turnserver.example.com:3478"),
                "username" to "user",
                "credential" to "password"
            )
        )
    }
}
```

---

## Flutter WebRTC Implementation

### Basic Peer Connection

```dart
// webrtc_service.dart
import 'package:flutter_webrtc/flutter_webrtc.dart';

class WebRtcService {
  late RTCPeerConnection _peerConnection;
  late RTCDataChannel _dataChannel;
  final Function(RTCVideoRenderer) onRemoteStream;
  
  WebRtcService({required this.onRemoteStream});
  
  Future<void> initializePeerConnection() async {
    final configuration = {
      'iceServers': [
        {
          'urls': [
            'stun:stun.l.google.com:19302',
            'stun:stun1.l.google.com:19302',
          ]
        },
        {
          'urls': ['turn:turnserver.example.com:3478'],
          'username': 'user',
          'credential': 'password',
        }
      ]
    };
    
    _peerConnection = await createPeerConnection(configuration);
    
    // Handle ICE candidates
    _peerConnection.onIceCandidate = (RTCIceCandidate candidate) {
      print('ICE Candidate: ${candidate.candidate}');
      // Send to signaling server
    };
    
    // Handle remote stream
    _peerConnection.onAddStream = (MediaStream stream) {
      print('Remote stream added');
      final renderer = RTCVideoRenderer();
      renderer.initialize().then((_) {
        renderer.srcObject = stream;
        onRemoteStream(renderer);
      });
    };
    
    // Handle connection state changes
    _peerConnection.onConnectionState = (RTCPeerConnectionState state) {
      print('Connection state: $state');
    };
  }
  
  Future<void> createOffer() async {
    final offer = await _peerConnection.createOffer();
    await _peerConnection.setLocalDescription(offer);
    
    // Send offer to signaling server
    print('Offer: ${offer.sdp}');
  }
  
  Future<void> handleAnswer(String sdp) async {
    final answer = RTCSessionDescription(sdp, 'answer');
    await _peerConnection.setRemoteDescription(answer);
  }
  
  Future<void> addIceCandidate(String candidate, int sdpMLineIndex, String? sdpMid) async {
    final iceCandidate = RTCIceCandidate(candidate, sdpMid, sdpMLineIndex);
    await _peerConnection.addCandidate(iceCandidate);
  }
  
  Future<void> addLocalStream(MediaStream stream) async {
    await _peerConnection.addStream(stream);
  }
  
  void dispose() {
    _peerConnection.close();
  }
}
```

### Video Rendering

```dart
// video_call_screen.dart
import 'package:flutter/material.dart';
import 'package:flutter_webrtc/flutter_webrtc.dart';

class VideoCallScreen extends StatefulWidget {
  @override
  _VideoCallScreenState createState() => _VideoCallScreenState();
}

class _VideoCallScreenState extends State<VideoCallScreen> {
  late RTCVideoRenderer _localRenderer;
  late RTCVideoRenderer _remoteRenderer;
  late WebRtcService _webRtcService;
  
  @override
  void initState() {
    super.initState();
    _initializeRenderers();
  }
  
  Future<void> _initializeRenderers() async {
    _localRenderer = RTCVideoRenderer();
    _remoteRenderer = RTCVideoRenderer();
    
    await _localRenderer.initialize();
    await _remoteRenderer.initialize();
    
    _webRtcService = WebRtcService(
      onRemoteStream: (renderer) {
        setState(() {
          _remoteRenderer = renderer;
        });
      },
    );
    
    await _webRtcService.initializePeerConnection();
    await _startLocalStream();
  }
  
  Future<void> _startLocalStream() async {
    final stream = await navigator.mediaDevices.getUserMedia({
      'audio': true,
      'video': {
        'mandatory': {
          'minWidth': 640,
          'minHeight': 480,
          'minFrameRate': 30,
        },
        'facingMode': 'user',
      }
    });
    
    _localRenderer.srcObject = stream;
    await _webRtcService.addLocalStream(stream);
    
    setState(() {});
  }
  
  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: Text('Video Call')),
      body: Stack(
        children: [
          // Remote video (full screen)
          RTCVideoView(_remoteRenderer),
          
          // Local video (picture-in-picture)
          Positioned(
            bottom: 20,
            right: 20,
            width: 120,
            height: 160,
            child: Container(
              decoration: BoxDecoration(
                border: Border.all(color: Colors.white),
                borderRadius: BorderRadius.circular(8),
              ),
              child: RTCVideoView(_localRenderer),
            ),
          ),
        ],
      ),
    );
  }
  
  @override
  void dispose() {
    _localRenderer.dispose();
    _remoteRenderer.dispose();
    _webRtcService.dispose();
    super.dispose();
  }
}
```

---

## Data Channels

### Creating Data Channels

```kotlin
// DataChannelManager.kt
import org.webrtc.DataChannel
import org.webrtc.PeerConnection

class DataChannelManager(
    private val peerConnection: PeerConnection
) {
    
    fun createDataChannel(label: String): DataChannel {
        val init = DataChannel.Init()
        init.ordered = true
        init.maxRetransmits = 3
        
        return peerConnection.createDataChannel(label, init)
    }
    
    fun setupDataChannelListener(dataChannel: DataChannel) {
        dataChannel.registerObserver(object : DataChannel.Observer {
            override fun onBufferedAmountChange(previousAmount: Long) {
                println("Buffered amount changed: $previousAmount")
            }
            
            override fun onStateChange() {
                println("Data channel state: ${dataChannel.state()}")
            }
            
            override fun onMessage(buffer: DataChannel.Buffer) {
                val data = String(buffer.data.array())
                println("Received: $data")
            }
        })
    }
    
    fun sendMessage(dataChannel: DataChannel, message: String) {
        val buffer = DataChannel.Buffer(
            java.nio.ByteBuffer.wrap(message.toByteArray()),
            false
        )
        dataChannel.send(buffer)
    }
}
```

### Flutter Data Channel

```dart
// data_channel_service.dart
import 'package:flutter_webrtc/flutter_webrtc.dart';

class DataChannelService {
  late RTCDataChannel _dataChannel;
  final Function(String) onMessageReceived;
  
  DataChannelService({required this.onMessageReceived});
  
  Future<void> createDataChannel(RTCPeerConnection peerConnection) async {
    _dataChannel = await peerConnection.createDataChannel(
      'chat',
      RTCDataChannelInit(
        ordered: true,
        maxRetransmits: 3,
      ),
    );
    
    _setupDataChannelListener();
  }
  
  void _setupDataChannelListener() {
    _dataChannel.onMessage = (RTCDataChannelMessage message) {
      final text = String.fromCharCodes(message.binary);
      onMessageReceived(text);
    };
    
    _dataChannel.onStateChange = () {
      print('Data channel state: ${_dataChannel.state}');
    };
  }
  
  void sendMessage(String message) {
    _dataChannel.send(RTCDataChannelMessage(message));
  }
  
  void close() {
    _dataChannel.close();
  }
}
```

---

## SFU Architecture

### Selective Forwarding Unit Pattern

SFU (Selective Forwarding Unit) is a server that receives media from each participant and forwards it to others without processing.

```
Participant A ──┐
                ├─→ SFU ──→ Participant B
Participant B ──┤         ├─→ Participant A
                ├─→ SFU ──→ Participant C
Participant C ──┘
```

### SFU Implementation Considerations

```kotlin
// SfuMediaServer.kt
/**
 * SFU (Selective Forwarding Unit) Architecture
 * 
 * Advantages:
 * - Lower server CPU (no transcoding)
 * - Lower latency (direct forwarding)
 * - Scalable (can handle many participants)
 * - Flexible (clients choose quality)
 * 
 * Disadvantages:
 * - Higher bandwidth (multiple streams)
 * - Client-side complexity (quality selection)
 * - No server-side recording
 * 
 * Use Cases:
 * - Video conferencing (5-50 participants)
 * - Live streaming with interaction
 * - Screen sharing
 */

// Popular SFU Solutions:
// - Mediasoup (open source, Node.js)
// - LiveKit (commercial, Go)
// - Ion-sfu (open source, Go)
// - Janus (open source, C)
```

---

## Connection Quality Monitoring

### WebRTC Statistics

```kotlin
// RtcStatsCollector.kt
import org.webrtc.PeerConnection
import org.webrtc.RTCStats

class RtcStatsCollector(
    private val peerConnection: PeerConnection
) {
    
    fun collectStats(onStatsComplete: (Map<String, Any>) -> Unit) {
        peerConnection.getStats { report ->
            val stats = mutableMapOf<String, Any>()
            
            report.statsMap.forEach { (key, value) ->
                when (value.type) {
                    "inbound-rtp" -> {
                        stats["inboundRtp"] = mapOf(
                            "bytesReceived" to (value.members["bytesReceived"] as? Number ?: 0),
                            "packetsLost" to (value.members["packetsLost"] as? Number ?: 0),
                            "jitter" to (value.members["jitter"] as? Number ?: 0),
                            "fractionLost" to (value.members["fractionLost"] as? Number ?: 0)
                        )
                    }
                    "outbound-rtp" -> {
                        stats["outboundRtp"] = mapOf(
                            "bytesSent" to (value.members["bytesSent"] as? Number ?: 0),
                            "framesSent" to (value.members["framesSent"] as? Number ?: 0),
                            "qualityLimitation" to (value.members["qualityLimitation"] as? String ?: "none")
                        )
                    }
                    "candidate-pair" -> {
                        stats["candidatePair"] = mapOf(
                            "currentRoundTripTime" to (value.members["currentRoundTripTime"] as? Number ?: 0),
                            "availableOutgoingBitrate" to (value.members["availableOutgoingBitrate"] as? Number ?: 0),
                            "state" to (value.members["state"] as? String ?: "unknown")
                        )
                    }
                }
            }
            
            onStatsComplete(stats)
        }
    }
}
```

### Flutter Statistics

```dart
// rtc_stats_monitor.dart
import 'package:flutter_webrtc/flutter_webrtc.dart';

class RtcStatsMonitor {
  final RTCPeerConnection peerConnection;
  final Function(Map<String, dynamic>) onStatsUpdate;
  
  RtcStatsMonitor({
    required this.peerConnection,
    required this.onStatsUpdate,
  });
  
  Future<void> startMonitoring() async {
    while (true) {
      try {
        final report = await peerConnection.getStats();
        
        final stats = <String, dynamic>{};
        
        for (final stat in report) {
          if (stat.type == 'inbound-rtp') {
            stats['inboundRtp'] = {
              'bytesReceived': stat.values['bytesReceived'],
              'packetsLost': stat.values['packetsLost'],
              'jitter': stat.values['jitter'],
            };
          } else if (stat.type == 'outbound-rtp') {
            stats['outboundRtp'] = {
              'bytesSent': stat.values['bytesSent'],
              'framesSent': stat.values['framesSent'],
            };
          } else if (stat.type == 'candidate-pair') {
            stats['candidatePair'] = {
              'currentRoundTripTime': stat.values['currentRoundTripTime'],
              'availableOutgoingBitrate': stat.values['availableOutgoingBitrate'],
            };
          }
        }
        
        onStatsUpdate(stats);
        
        await Future.delayed(Duration(seconds: 1));
      } catch (e) {
        print('Error collecting stats: $e');
      }
    }
  }
}
```

---

## Best Practices

1. **Use STUN/TURN**: Always configure STUN and TURN servers for NAT traversal
2. **Monitor Connection Quality**: Track RTT, packet loss, and jitter
3. **Implement Fallback**: Have fallback signaling mechanisms
4. **Handle Disconnections**: Implement reconnection logic
5. **Optimize Media**: Use appropriate codecs and bitrates
6. **Test Thoroughly**: Test with various network conditions
7. **Secure Signaling**: Use TLS for signaling connections
8. **Monitor Resources**: Track CPU and memory usage

---

## Related Guides

- [Protocol Comparison](./protocol-comparison.md)
- [Scaling & High Availability](./scaling-high-availability.md)
- [Security Patterns](./security-patterns.md)
- [Observability & Metrics](./observability-metrics.md)

---

**Last Updated**: November 2025
**Research Sources**:

- WebRTC.org Official Documentation
- Mediasoup Documentation
- LiveKit Architecture Guide
- WebRTC Security Best Practices
