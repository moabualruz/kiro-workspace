import 'dart:async';
import 'package:flutter_webrtc/flutter_webrtc.dart';
import 'package:logger/logger.dart';

/// WebRTC connection state
enum WebRTCState {
  idle,
  connecting,
  connected,
  disconnected,
  failed,
}

/// WebRTC peer connection model
class RTCPeerModel {
  final String peerId;
  final RTCPeerConnection peerConnection;
  final RTCDataChannel? dataChannel;
  final List<MediaStream> remoteStreams;

  RTCPeerModel({
    required this.peerId,
    required this.peerConnection,
    this.dataChannel,
    this.remoteStreams = const [],
  });
}

/// WebRTC service for audio/video calls and data channels
class WebRTCService {
  final Logger logger;
  final Map<String, RTCConfiguration> iceServers;

  late RTCPeerConnection _localPeerConnection;
  MediaStream? _localStream;
  final Map<String, RTCPeerModel> _peers = {};
  
  WebRTCState _state = WebRTCState.idle;
  
  final StreamController<WebRTCState> _stateController = StreamController.broadcast();
  final StreamController<MediaStream> _remoteStreamController = StreamController.broadcast();
  final StreamController<String> _errorController = StreamController.broadcast();
  final StreamController<RTCIceCandidate> _iceCandidateController = StreamController.broadcast();
  final StreamController<RTCSessionDescription> _offerController = StreamController.broadcast();

  WebRTCService({
    Logger? logger,
    Map<String, RTCConfiguration>? iceServers,
  })  : logger = logger ?? Logger(),
        iceServers = iceServers ?? _defaultIceServers();

  /// Get current connection state
  WebRTCState get state => _state;

  /// Stream of state changes
  Stream<WebRTCState> get stateStream => _stateController.stream;

  /// Stream of remote streams
  Stream<MediaStream> get remoteStreamStream => _remoteStreamController.stream;

  /// Stream of errors
  Stream<String> get errorStream => _errorController.stream;

  /// Stream of ICE candidates
  Stream<RTCIceCandidate> get iceCandidateStream => _iceCandidateController.stream;

  /// Stream of offers
  Stream<RTCSessionDescription> get offerStream => _offerController.stream;

  /// Get local stream
  MediaStream? get localStream => _localStream;

  /// Get remote streams
  List<MediaStream> getRemoteStreams(String peerId) {
    return _peers[peerId]?.remoteStreams ?? [];
  }

  /// Initialize WebRTC
  Future<void> initialize() async {
    try {
      _updateState(WebRTCState.connecting);

      final configuration = {
        'iceServers': [
          {
            'urls': ['stun:stun.l.google.com:19302', 'stun:stun1.l.google.com:19302']
          }
        ]
      };

      _localPeerConnection = await createPeerConnection(configuration);

      _localPeerConnection.onIceCandidate = (candidate) {
        _iceCandidateController.add(candidate);
        logger.d('ICE candidate: ${candidate.candidate}');
      };

      _localPeerConnection.onConnectionState = (state) {
        logger.i('Connection state: $state');
        if (state == RTCPeerConnectionState.RTCPeerConnectionStateConnected) {
          _updateState(WebRTCState.connected);
        } else if (state == RTCPeerConnectionState.RTCPeerConnectionStateFailed) {
          _updateState(WebRTCState.failed);
        } else if (state == RTCPeerConnectionState.RTCPeerConnectionStateDisconnected) {
          _updateState(WebRTCState.disconnected);
        }
      };

      _updateState(WebRTCState.idle);
      logger.i('WebRTC initialized');
    } catch (e) {
      logger.e('Failed to initialize WebRTC: $e');
      _updateState(WebRTCState.failed);
      _errorController.add('Failed to initialize: $e');
    }
  }

  /// Get local media stream
  Future<MediaStream> getLocalStream({
    bool audio = true,
    bool video = true,
  }) async {
    try {
      final constraints = {
        'audio': audio,
        'video': video
            ? {
                'mandatory': {
                  'minWidth': 640,
                  'minHeight': 480,
                  'minFrameRate': 30,
                },
                'facingMode': 'user',
              }
            : false,
      };

      _localStream = await navigator.mediaDevices.getUserMedia(constraints);
      
      for (final track in _localStream!.getTracks()) {
        await _localPeerConnection.addTrack(track, _localStream!);
      }

      logger.i('Local stream obtained');
      return _localStream!;
    } catch (e) {
      logger.e('Failed to get local stream: $e');
      _errorController.add('Failed to get local stream: $e');
      rethrow;
    }
  }

  /// Create offer for peer
  Future<RTCSessionDescription> createOffer(String peerId) async {
    try {
      final offer = await _localPeerConnection.createOffer();
      await _localPeerConnection.setLocalDescription(offer);
      
      _offerController.add(offer);
      logger.i('Offer created for peer: $peerId');
      
      return offer;
    } catch (e) {
      logger.e('Failed to create offer: $e');
      _errorController.add('Failed to create offer: $e');
      rethrow;
    }
  }

  /// Create answer for peer
  Future<RTCSessionDescription> createAnswer(
    String peerId,
    RTCSessionDescription offer,
  ) async {
    try {
      await _localPeerConnection.setRemoteDescription(offer);
      final answer = await _localPeerConnection.createAnswer();
      await _localPeerConnection.setLocalDescription(answer);
      
      logger.i('Answer created for peer: $peerId');
      return answer;
    } catch (e) {
      logger.e('Failed to create answer: $e');
      _errorController.add('Failed to create answer: $e');
      rethrow;
    }
  }

  /// Set remote description
  Future<void> setRemoteDescription(
    String peerId,
    RTCSessionDescription description,
  ) async {
    try {
      await _localPeerConnection.setRemoteDescription(description);
      logger.i('Remote description set for peer: $peerId');
    } catch (e) {
      logger.e('Failed to set remote description: $e');
      _errorController.add('Failed to set remote description: $e');
      rethrow;
    }
  }

  /// Add ICE candidate
  Future<void> addIceCandidate(
    String peerId,
    RTCIceCandidate candidate,
  ) async {
    try {
      await _localPeerConnection.addCandidate(candidate);
      logger.d('ICE candidate added for peer: $peerId');
    } catch (e) {
      logger.e('Failed to add ICE candidate: $e');
    }
  }

  /// Create data channel
  Future<RTCDataChannel> createDataChannel(
    String peerId,
    String label,
  ) async {
    try {
      final dataChannel = await _localPeerConnection.createDataChannel(
        label,
        RTCDataChannelInit(),
      );
      
      _setupDataChannelListeners(dataChannel);
      logger.i('Data channel created: $label');
      
      return dataChannel;
    } catch (e) {
      logger.e('Failed to create data channel: $e');
      _errorController.add('Failed to create data channel: $e');
      rethrow;
    }
  }

  /// Enable screen sharing
  Future<MediaStream> getScreenShare() async {
    try {
      final screenStream = await navigator.mediaDevices.getDisplayMedia({
        'video': {
          'mandatory': {
            'chromeMediaSource': 'desktop',
          }
        }
      });

      for (final track in screenStream.getTracks()) {
        final sender = _localPeerConnection.getSenders().firstWhere(
          (s) => s.track?.kind == 'video',
          orElse: () => throw Exception('No video sender found'),
        );
        await sender.replaceTrack(track);
      }

      logger.i('Screen sharing enabled');
      return screenStream;
    } catch (e) {
      logger.e('Failed to get screen share: $e');
      _errorController.add('Failed to get screen share: $e');
      rethrow;
    }
  }

  /// Stop screen sharing
  Future<void> stopScreenShare(MediaStream screenStream) async {
    try {
      for (final track in screenStream.getTracks()) {
        await track.stop();
      }
      logger.i('Screen sharing stopped');
    } catch (e) {
      logger.e('Failed to stop screen share: $e');
    }
  }

  /// Close peer connection
  Future<void> closePeer(String peerId) async {
    try {
      final peer = _peers[peerId];
      if (peer != null) {
        await peer.peerConnection.close();
        _peers.remove(peerId);
        logger.i('Peer connection closed: $peerId');
      }
    } catch (e) {
      logger.e('Failed to close peer: $e');
    }
  }

  /// Dispose WebRTC
  Future<void> dispose() async {
    try {
      if (_localStream != null) {
        for (final track in _localStream!.getTracks()) {
          await track.stop();
        }
      }

      for (final peerId in _peers.keys.toList()) {
        await closePeer(peerId);
      }

      await _localPeerConnection.close();
      
      _stateController.close();
      _remoteStreamController.close();
      _errorController.close();
      _iceCandidateController.close();
      _offerController.close();
      
      logger.i('WebRTC disposed');
    } catch (e) {
      logger.e('Error disposing WebRTC: $e');
    }
  }

  /// Setup data channel listeners
  void _setupDataChannelListeners(RTCDataChannel dataChannel) {
    dataChannel.onMessage = (RTCDataChannelMessage message) {
      logger.d('Data channel message: ${message.text}');
    };

    dataChannel.onBufferedAmountLow = () {
      logger.d('Data channel buffered amount low');
    };

    dataChannel.onStateChange = () {
      logger.d('Data channel state: ${dataChannel.state}');
    };
  }

  /// Update state
  void _updateState(WebRTCState newState) {
    if (_state != newState) {
      _state = newState;
      _stateController.add(newState);
    }
  }

  /// Default ICE servers
  static Map<String, RTCConfiguration> _defaultIceServers() {
    return {
      'default': RTCConfiguration(
        iceServers: [
          RTCIceServer(
            urls: ['stun:stun.l.google.com:19302', 'stun:stun1.l.google.com:19302'],
          ),
        ],
      ),
    };
  }
}
