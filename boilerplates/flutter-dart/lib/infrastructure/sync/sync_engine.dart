import 'dart:convert';
import '../database/database.dart';
import 'network_monitor.dart';

/// Sync engine for managing offline operations and synchronization
class SyncEngine {
  final AppDatabase _database;
  final NetworkMonitor _networkMonitor;
  bool _syncInProgress = false;

  SyncEngine(this._database, this._networkMonitor) {
    _setupNetworkListener();
  }

  /// Queue an operation for sync
  Future<void> queueOperation({
    required String operation,
    required String entityType,
    required String entityId,
    Map<String, dynamic>? data,
  }) async {
    await _database.addToSyncQueue(
      operation: operation,
      entityType: entityType,
      entityId: entityId,
      data: data != null ? jsonEncode(data) : null,
    );

    // Try to sync immediately if online
    if (_networkMonitor.isOnline) {
      await sync();
    }
  }

  /// Sync all queued operations
  Future<void> sync() async {
    if (_syncInProgress || !_networkMonitor.isOnline) {
      return;
    }

    _syncInProgress = true;

    try {
      final items = await _database.getAllSyncQueueItems();

      for (final item in items) {
        try {
          await _syncItem(item);
          await _database.deleteSyncQueueItem(item.id);
        } catch (error) {
          print('Failed to sync item: $item, error: $error');

          // Increment retry count
          await _database.updateSyncQueueRetryCount(
            item.id,
            item.retryCount + 1,
          );

          // Remove item if retry count exceeds limit
          if (item.retryCount >= 3) {
            print('Max retries exceeded, removing item: $item');
            await _database.deleteSyncQueueItem(item.id);
          }
        }
      }
    } finally {
      _syncInProgress = false;
    }
  }

  /// Sync a single item
  Future<void> _syncItem(SyncQueueData item) async {
    // TODO: Implement actual API calls
    // This is a placeholder for demonstration
    print('Syncing item: $item');

    // Simulate API call
    await Future.delayed(const Duration(milliseconds: 100));

    // Example API call structure:
    // final response = await http.post(
    //   Uri.parse('/api/${item.entityType}/${item.entityId}'),
    //   headers: {'Content-Type': 'application/json'},
    //   body: item.data,
    // );
    //
    // if (response.statusCode != 200) {
    //   throw Exception('Sync failed: ${response.body}');
    // }
  }

  /// Get pending sync count
  Future<int> getPendingCount() async {
    return await _database.getSyncQueueCount();
  }

  /// Clear sync queue
  Future<void> clearQueue() async {
    await _database.clearSyncQueue();
  }

  /// Setup network listener to auto-sync when online
  void _setupNetworkListener() {
    _networkMonitor.onOnline(() {
      print('Network online, starting sync...');
      sync();
    });
  }
}
