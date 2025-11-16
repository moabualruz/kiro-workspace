import 'package:flutter/material.dart';
import 'package:flutter_webrtc/flutter_webrtc.dart';
import 'package:real_time/real_time.dart';

/// Video call screen widget
class VideoCallScreen extends StatefulWidget {
  final String callId;
  final String userId;
  final WebRTCService webrtcService;
  final WebSocketService webSocketService;

  const VideoCallScreen({
    Key? key,
    required this.callId,
    required this.userId,
    required this.webrtcService,
    required this.webSocketService,
  }) : super(key: key);

  @override
  State<VideoCallScreen> createState() => _VideoCallScreenState();
}

class _VideoCallScreenState extends State<VideoCallScreen> {
  late WebRTCService _webrtc;
  late WebSocketService _ws;
  
  RTCVideoRenderer? _localRenderer;
  RTCVideoRenderer? _remoteRenderer;
  bool _isMuted = false;
  bool _isVideoEnabled = true;
  bool _isScreenSharing = false;

  @override
  void initState() {
    super.initState();
    _webrtc = widget.webrtcService;
    _ws = widget.webSocketService;
    _initializeCall();
  }

  Future<void> _initializeCall() async {
    try {
      // Initialize renderers
      _localRenderer = RTCVideoRenderer();
      _remoteRenderer = RTCVideoRenderer();
      
      await _localRenderer!.initialize();
      await _remoteRenderer!.initialize();

      // Initialize WebRTC
      await _webrtc.initialize();

      // Get local stream
      final localStream = await _webrtc.getLocalStream(
        audio: true,
        video: true,
      );

      setState(() {
        _localRenderer!.srcObject = localStream;
      });

      // Listen for remote streams
      _webrtc.remoteStreamStream.listen((remoteStream) {
        setState(() {
          _remoteRenderer!.srcObject = remoteStream;
        });
      });

      // Listen for errors
      _webrtc.errorStream.listen((error) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Error: $error')),
        );
      });

      // Subscribe to call signaling
      _ws.subscribe('call:${widget.callId}');
      _ws.messageStream.listen(_handleSignalingMessage);

      logger.i('Video call initialized');
    } catch (e) {
      logger.e('Failed to initialize call: $e');
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Failed to initialize call: $e')),
      );
    }
  }

  void _handleSignalingMessage(WebSocketMessage message) {
    if (message.type == 'call:offer') {
      _handleOffer(message.data);
    } else if (message.type == 'call:answer') {
      _handleAnswer(message.data);
    } else if (message.type == 'call:ice-candidate') {
      _handleIceCandidate(message.data);
    }
  }

  Future<void> _handleOffer(dynamic data) async {
    try {
      final offerData = data as Map<String, dynamic>;
      final offer = RTCSessionDescription(
        offerData['sdp'] as String,
        offerData['type'] as String,
      );

      final answer = await _webrtc.createAnswer(widget.userId, offer);

      _ws.send(WebSocketMessage(
        type: 'call:answer',
        data: {
          'callId': widget.callId,
          'sdp': answer.sdp,
          'type': answer.type,
        },
      ));
    } catch (e) {
      logger.e('Failed to handle offer: $e');
    }
  }

  Future<void> _handleAnswer(dynamic data) async {
    try {
      final answerData = data as Map<String, dynamic>;
      final answer = RTCSessionDescription(
        answerData['sdp'] as String,
        answerData['type'] as String,
      );

      await _webrtc.setRemoteDescription(widget.userId, answer);
    } catch (e) {
      logger.e('Failed to handle answer: $e');
    }
  }

  Future<void> _handleIceCandidate(dynamic data) async {
    try {
      final candidateData = data as Map<String, dynamic>;
      final candidate = RTCIceCandidate(
        candidateData['candidate'] as String,
        candidateData['sdpMLineIndex'] as int,
        candidateData['sdpMid'] as String?,
      );

      await _webrtc.addIceCandidate(widget.userId, candidate);
    } catch (e) {
      logger.e('Failed to add ICE candidate: $e');
    }
  }

  void _toggleMute() {
    setState(() {
      _isMuted = !_isMuted;
    });
  }

  void _toggleVideo() {
    setState(() {
      _isVideoEnabled = !_isVideoEnabled;
    });
  }

  Future<void> _toggleScreenShare() async {
    try {
      if (_isScreenSharing) {
        // Stop screen sharing
        setState(() {
          _isScreenSharing = false;
        });
      } else {
        // Start screen sharing
        final screenStream = await _webrtc.getScreenShare();
        setState(() {
          _isScreenSharing = true;
          _localRenderer!.srcObject = screenStream;
        });
      }
    } catch (e) {
      logger.e('Failed to toggle screen share: $e');
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Failed to toggle screen share: $e')),
      );
    }
  }

  Future<void> _endCall() async {
    try {
      await _webrtc.closePeer(widget.userId);
      await _webrtc.dispose();
      _ws.unsubscribe('call:${widget.callId}');
      
      if (mounted) {
        Navigator.of(context).pop();
      }
    } catch (e) {
      logger.e('Failed to end call: $e');
    }
  }

  @override
  void dispose() {
    _localRenderer?.dispose();
    _remoteRenderer?.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('Video Call'),
      ),
      body: Stack(
        children: [
          // Remote video
          if (_remoteRenderer != null)
            RTCVideoView(
              _remoteRenderer!,
              objectFit: RTCVideoViewObjectFit.RTCVideoViewObjectFitCover,
            ),
          
          // Local video (PiP)
          Positioned(
            bottom: 16,
            right: 16,
            width: 120,
            height: 160,
            child: Container(
              decoration: BoxDecoration(
                border: Border.all(color: Colors.white),
                borderRadius: BorderRadius.circular(8),
              ),
              child: _localRenderer != null
                  ? RTCVideoView(
                      _localRenderer!,
                      objectFit: RTCVideoViewObjectFit.RTCVideoViewObjectFitCover,
                    )
                  : const Center(child: CircularProgressIndicator()),
            ),
          ),

          // Controls
          Positioned(
            bottom: 16,
            left: 16,
            right: 16,
            child: Row(
              mainAxisAlignment: MainAxisAlignment.spaceEvenly,
              children: [
                FloatingActionButton(
                  onPressed: _toggleMute,
                  backgroundColor: _isMuted ? Colors.red : Colors.blue,
                  child: Icon(_isMuted ? Icons.mic_off : Icons.mic),
                ),
                FloatingActionButton(
                  onPressed: _toggleVideo,
                  backgroundColor: _isVideoEnabled ? Colors.blue : Colors.red,
                  child: Icon(_isVideoEnabled ? Icons.videocam : Icons.videocam_off),
                ),
                FloatingActionButton(
                  onPressed: _toggleScreenShare,
                  backgroundColor: _isScreenSharing ? Colors.orange : Colors.blue,
                  child: const Icon(Icons.screen_share),
                ),
                FloatingActionButton(
                  onPressed: _endCall,
                  backgroundColor: Colors.red,
                  child: const Icon(Icons.call_end),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

// Logger instance for this widget
final logger = Logger();

import 'package:logger/logger.dart';
