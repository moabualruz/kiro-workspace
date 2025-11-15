import 'dart:async';
import 'package:connectivity_plus/connectivity_plus.dart';

/// Network monitor for detecting online/offline status
class NetworkMonitor {
  final Connectivity _connectivity = Connectivity();
  final List<void Function()> _onlineCallbacks = [];
  final List<void Function()> _offlineCallbacks = [];
  StreamSubscription<List<ConnectivityResult>>? _subscription;
  bool _isOnline = true;

  NetworkMonitor() {
    _init();
  }

  /// Initialize network monitoring
  Future<void> _init() async {
    // Check initial connectivity
    final result = await _connectivity.checkConnectivity();
    _isOnline = _isConnected(result);

    // Listen for connectivity changes
    _subscription = _connectivity.onConnectivityChanged.listen((result) {
      final wasOnline = _isOnline;
      _isOnline = _isConnected(result);

      if (_isOnline && !wasOnline) {
        _handleOnline();
      } else if (!_isOnline && wasOnline) {
        _handleOffline();
      }
    });
  }

  /// Check if currently online
  bool get isOnline => _isOnline;

  /// Register callback for online event
  void onOnline(void Function() callback) {
    _onlineCallbacks.add(callback);
  }

  /// Register callback for offline event
  void onOffline(void Function() callback) {
    _offlineCallbacks.add(callback);
  }

  /// Handle online event
  void _handleOnline() {
    print('Network status: online');
    for (final callback in _onlineCallbacks) {
      callback();
    }
  }

  /// Handle offline event
  void _handleOffline() {
    print('Network status: offline');
    for (final callback in _offlineCallbacks) {
      callback();
    }
  }

  /// Check if connectivity result indicates connection
  bool _isConnected(List<ConnectivityResult> result) {
    return result.isNotEmpty &&
        !result.contains(ConnectivityResult.none);
  }

  /// Dispose resources
  void dispose() {
    _subscription?.cancel();
  }
}
