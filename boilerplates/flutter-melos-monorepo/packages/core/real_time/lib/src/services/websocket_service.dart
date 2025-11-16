import 'dart:async';
import 'dart:convert';
import 'package:logger/logger.dart';
import 'package:web_socket_channel/web_socket_channel.dart';
import 'package:connectivity_plus/connectivity_plus.dart';

/// WebSocket connection state
enum WebSocketState {
  disconnected,
  connecting,
  connected,
  reconnecting,
  error,
}

/// WebSocket message model
class WebSocketMessage {
  final String type;
  final dynamic data;
  final String? messageId;
  final int? timestamp;

  WebSocketMessage({
    required this.type,
    required this.data,
    this.messageId,
    this.timestamp,
  });

  factory WebSocketMessage.fromJson(Map<String, dynamic> json) {
    return WebSocketMessage(
      type: json['type'] as String,
      data: json['data'],
      messageId: json['messageId'] as String?,
      timestamp: json['timestamp'] as int?,
    );
  }

  Map<String, dynamic> toJson() => {
    'type': type,
    'data': data,
    'messageId': messageId,
    'timestamp': timestamp ?? DateTime.now().millisecondsSinceEpoch,
  };
}

/// WebSocket service with automatic reconnection and message queuing
class WebSocketService {
  final String url;
  final String? tenantId;
  final String? authToken;
  final Duration reconnectDelay;
  final int maxReconnectAttempts;
  final Logger logger;

  late WebSocketChannel _channel;
  WebSocketState _state = WebSocketState.disconnected;
  int _reconnectAttempts = 0;
  Timer? _reconnectTimer;
  Timer? _heartbeatTimer;
  
  final List<WebSocketMessage> _messageQueue = [];
  final Map<String, Completer<dynamic>> _pendingRequests = {};
  
  final StreamController<WebSocketState> _stateController = StreamController.broadcast();
  final StreamController<WebSocketMessage> _messageController = StreamController.broadcast();
  final StreamController<String> _errorController = StreamController.broadcast();
  
  late StreamSubscription<ConnectivityResult> _connectivitySubscription;

  WebSocketService({
    required this.url,
    this.tenantId,
    this.authToken,
    this.reconnectDelay = const Duration(seconds: 3),
    this.maxReconnectAttempts = 10,
    Logger? logger,
  }) : logger = logger ?? Logger();

  /// Get current connection state
  WebSocketState get state => _state;

  /// Stream of connection state changes
  Stream<WebSocketState> get stateStream => _stateController.stream;

  /// Stream of incoming messages
  Stream<WebSocketMessage> get messageStream => _messageController.stream;

  /// Stream of errors
  Stream<String> get errorStream => _errorController.stream;

  /// Connect to WebSocket server
  Future<void> connect() async {
    if (_state == WebSocketState.connected || _state == WebSocketState.connecting) {
      logger.w('Already connected or connecting');
      return;
    }

    _updateState(WebSocketState.connecting);

    try {
      final uri = Uri.parse(url);
      final headers = <String, dynamic>{
        if (authToken != null) 'Authorization': 'Bearer $authToken',
        if (tenantId != null) 'X-Tenant-ID': tenantId,
      };

      _channel = WebSocketChannel.connect(
        uri,
        headers: headers,
      );

      _channel.stream.listen(
        _handleMessage,
        onError: _handleError,
        onDone: _handleDone,
      );

      _updateState(WebSocketState.connected);
      _reconnectAttempts = 0;
      _startHeartbeat();
      _flushMessageQueue();
      
      logger.i('WebSocket connected to $url');
    } catch (e) {
      logger.e('Failed to connect: $e');
      _updateState(WebSocketState.error);
      _scheduleReconnect();
    }

    // Listen to connectivity changes
    _connectivitySubscription = Connectivity().onConnectivityChanged.listen(
      (result) {
        if (result == ConnectivityResult.none) {
          disconnect();
        } else if (_state == WebSocketState.disconnected) {
          connect();
        }
      },
    );
  }

  /// Disconnect from WebSocket server
  Future<void> disconnect() async {
    _reconnectTimer?.cancel();
    _heartbeatTimer?.cancel();
    _connectivitySubscription.cancel();
    
    try {
      await _channel.sink.close();
    } catch (e) {
      logger.e('Error closing channel: $e');
    }

    _updateState(WebSocketState.disconnected);
    logger.i('WebSocket disconnected');
  }

  /// Send a message
  Future<void> send(WebSocketMessage message) async {
    if (_state == WebSocketState.connected) {
      try {
        _channel.sink.add(jsonEncode(message.toJson()));
        logger.d('Message sent: ${message.type}');
      } catch (e) {
        logger.e('Error sending message: $e');
        _messageQueue.add(message);
      }
    } else {
      _messageQueue.add(message);
      logger.d('Message queued (not connected): ${message.type}');
    }
  }

  /// Send a message and wait for response
  Future<dynamic> sendAndWait(
    WebSocketMessage message, {
    Duration timeout = const Duration(seconds: 30),
  }) async {
    final completer = Completer<dynamic>();
    final messageId = message.messageId ?? _generateMessageId();
    
    _pendingRequests[messageId] = completer;

    try {
      await send(WebSocketMessage(
        type: message.type,
        data: message.data,
        messageId: messageId,
      ));

      return await completer.future.timeout(timeout);
    } finally {
      _pendingRequests.remove(messageId);
    }
  }

  /// Subscribe to a channel
  Future<void> subscribe(String channel) async {
    await send(WebSocketMessage(
      type: 'subscribe',
      data: {'channel': channel},
    ));
  }

  /// Unsubscribe from a channel
  Future<void> unsubscribe(String channel) async {
    await send(WebSocketMessage(
      type: 'unsubscribe',
      data: {'channel': channel},
    ));
  }

  /// Handle incoming message
  void _handleMessage(dynamic message) {
    try {
      final json = jsonDecode(message as String) as Map<String, dynamic>;
      final wsMessage = WebSocketMessage.fromJson(json);

      // Handle response to pending request
      if (wsMessage.messageId != null && _pendingRequests.containsKey(wsMessage.messageId)) {
        _pendingRequests[wsMessage.messageId]!.complete(wsMessage.data);
      } else {
        _messageController.add(wsMessage);
      }

      logger.d('Message received: ${wsMessage.type}');
    } catch (e) {
      logger.e('Error parsing message: $e');
      _errorController.add('Failed to parse message: $e');
    }
  }

  /// Handle error
  void _handleError(dynamic error) {
    logger.e('WebSocket error: $error');
    _updateState(WebSocketState.error);
    _errorController.add(error.toString());
    _scheduleReconnect();
  }

  /// Handle connection closed
  void _handleDone() {
    logger.i('WebSocket connection closed');
    _updateState(WebSocketState.disconnected);
    _scheduleReconnect();
  }

  /// Update connection state
  void _updateState(WebSocketState newState) {
    if (_state != newState) {
      _state = newState;
      _stateController.add(newState);
    }
  }

  /// Schedule reconnection
  void _scheduleReconnect() {
    if (_reconnectAttempts >= maxReconnectAttempts) {
      logger.e('Max reconnection attempts reached');
      _updateState(WebSocketState.error);
      return;
    }

    _reconnectAttempts++;
    _updateState(WebSocketState.reconnecting);

    _reconnectTimer = Timer(reconnectDelay, () {
      logger.i('Attempting to reconnect (${_reconnectAttempts}/$maxReconnectAttempts)');
      connect();
    });
  }

  /// Start heartbeat to keep connection alive
  void _startHeartbeat() {
    _heartbeatTimer?.cancel();
    _heartbeatTimer = Timer.periodic(Duration(seconds: 30), (_) {
      if (_state == WebSocketState.connected) {
        send(WebSocketMessage(
          type: 'ping',
          data: {},
        ));
      }
    });
  }

  /// Flush queued messages
  void _flushMessageQueue() {
    while (_messageQueue.isNotEmpty && _state == WebSocketState.connected) {
      final message = _messageQueue.removeAt(0);
      send(message);
    }
  }

  /// Generate unique message ID
  String _generateMessageId() {
    return '${DateTime.now().millisecondsSinceEpoch}_${_messageQueue.length}';
  }

  /// Dispose resources
  void dispose() {
    _stateController.close();
    _messageController.close();
    _errorController.close();
    _reconnectTimer?.cancel();
    _heartbeatTimer?.cancel();
    _connectivitySubscription.cancel();
  }
}
