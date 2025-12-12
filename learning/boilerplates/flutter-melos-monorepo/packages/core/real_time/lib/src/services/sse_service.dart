import 'dart:async';
import 'dart:convert';
import 'package:http/http.dart' as http;
import 'package:logger/logger.dart';

/// SSE event model
class SSEEvent {
  final String id;
  final String event;
  final String data;
  final int? retry;

  SSEEvent({
    required this.id,
    required this.event,
    required this.data,
    this.retry,
  });

  factory SSEEvent.parse(String line) {
    if (line.startsWith('id:')) {
      return SSEEvent(
        id: line.substring(3).trim(),
        event: '',
        data: '',
      );
    } else if (line.startsWith('event:')) {
      return SSEEvent(
        id: '',
        event: line.substring(6).trim(),
        data: '',
      );
    } else if (line.startsWith('data:')) {
      return SSEEvent(
        id: '',
        event: '',
        data: line.substring(5).trim(),
      );
    } else if (line.startsWith('retry:')) {
      return SSEEvent(
        id: '',
        event: '',
        data: '',
        retry: int.tryParse(line.substring(6).trim()),
      );
    }
    return SSEEvent(id: '', event: '', data: '');
  }

  Map<String, dynamic> toJson() {
    try {
      return jsonDecode(data) as Map<String, dynamic>;
    } catch (e) {
      return {'raw': data};
    }
  }
}

/// SSE connection state
enum SSEState {
  disconnected,
  connecting,
  connected,
  reconnecting,
  error,
}

/// SSE service for server-sent events
class SSEService {
  final String url;
  final String? tenantId;
  final String? authToken;
  final Duration reconnectDelay;
  final int maxReconnectAttempts;
  final Logger logger;

  late http.Client _httpClient;
  late http.StreamedResponse _response;
  
  SSEState _state = SSEState.disconnected;
  int _reconnectAttempts = 0;
  Timer? _reconnectTimer;
  String _lastEventId = '';
  
  final StreamController<SSEState> _stateController = StreamController.broadcast();
  final StreamController<SSEEvent> _eventController = StreamController.broadcast();
  final StreamController<String> _errorController = StreamController.broadcast();

  SSEService({
    required this.url,
    this.tenantId,
    this.authToken,
    this.reconnectDelay = const Duration(seconds: 3),
    this.maxReconnectAttempts = 10,
    Logger? logger,
  }) : logger = logger ?? Logger();

  /// Get current connection state
  SSEState get state => _state;

  /// Stream of connection state changes
  Stream<SSEState> get stateStream => _stateController.stream;

  /// Stream of incoming events
  Stream<SSEEvent> get eventStream => _eventController.stream;

  /// Stream of errors
  Stream<String> get errorStream => _errorController.stream;

  /// Connect to SSE endpoint
  Future<void> connect() async {
    if (_state == SSEState.connected || _state == SSEState.connecting) {
      logger.w('Already connected or connecting');
      return;
    }

    _updateState(SSEState.connecting);

    try {
      _httpClient = http.Client();
      
      final uri = Uri.parse(url);
      final request = http.Request('GET', uri);
      
      request.headers['Accept'] = 'text/event-stream';
      request.headers['Cache-Control'] = 'no-cache';
      
      if (authToken != null) {
        request.headers['Authorization'] = 'Bearer $authToken';
      }
      
      if (tenantId != null) {
        request.headers['X-Tenant-ID'] = tenantId!;
      }
      
      if (_lastEventId.isNotEmpty) {
        request.headers['Last-Event-ID'] = _lastEventId;
      }

      _response = await _httpClient.send(request);

      if (_response.statusCode != 200) {
        throw Exception('Failed to connect: ${_response.statusCode}');
      }

      _updateState(SSEState.connected);
      _reconnectAttempts = 0;
      
      _response.stream
          .transform(utf8.decoder)
          .transform(const LineSplitter())
          .listen(
            _handleLine,
            onError: _handleError,
            onDone: _handleDone,
          );

      logger.i('SSE connected to $url');
    } catch (e) {
      logger.e('Failed to connect: $e');
      _updateState(SSEState.error);
      _errorController.add(e.toString());
      _scheduleReconnect();
    }
  }

  /// Disconnect from SSE endpoint
  Future<void> disconnect() async {
    _reconnectTimer?.cancel();
    
    try {
      _httpClient.close();
    } catch (e) {
      logger.e('Error closing HTTP client: $e');
    }

    _updateState(SSEState.disconnected);
    logger.i('SSE disconnected');
  }

  /// Handle incoming line
  void _handleLine(String line) {
    if (line.isEmpty) {
      // Empty line indicates end of event
      return;
    }

    if (line.startsWith(':')) {
      // Comment line, ignore
      return;
    }

    final event = SSEEvent.parse(line);

    if (event.id.isNotEmpty) {
      _lastEventId = event.id;
    }

    if (event.data.isNotEmpty) {
      _eventController.add(event);
      logger.d('Event received: ${event.event}');
    }
  }

  /// Handle error
  void _handleError(dynamic error) {
    logger.e('SSE error: $error');
    _updateState(SSEState.error);
    _errorController.add(error.toString());
    _scheduleReconnect();
  }

  /// Handle connection closed
  void _handleDone() {
    logger.i('SSE connection closed');
    _updateState(SSEState.disconnected);
    _scheduleReconnect();
  }

  /// Update connection state
  void _updateState(SSEState newState) {
    if (_state != newState) {
      _state = newState;
      _stateController.add(newState);
    }
  }

  /// Schedule reconnection
  void _scheduleReconnect() {
    if (_reconnectAttempts >= maxReconnectAttempts) {
      logger.e('Max reconnection attempts reached');
      _updateState(SSEState.error);
      return;
    }

    _reconnectAttempts++;
    _updateState(SSEState.reconnecting);

    _reconnectTimer = Timer(reconnectDelay, () {
      logger.i('Attempting to reconnect (${_reconnectAttempts}/$maxReconnectAttempts)');
      connect();
    });
  }

  /// Dispose resources
  void dispose() {
    _stateController.close();
    _eventController.close();
    _errorController.close();
    _reconnectTimer?.cancel();
  }
}
