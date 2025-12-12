import 'package:logger/logger.dart';
import 'database.dart';
import 'models/sync_operation.dart';

/// Sync queue manager for offline-first architecture
class SyncQueueManager {
  final AppDatabase _database;
  final Logger _logger;

  SyncQueueManager({
    required AppDatabase database,
    required Logger logger,
  })  : _database = database,
        _logger = logger;

  /// Add operation to sync queue
  Future<int> addOperation(SyncOperationModel operation) async {
    _logger.d('Adding operation to sync queue: ${operation.operation}');
    
    return await _database.into(_database.syncQueue).insert(
          SyncQueueCompanion.insert(
            operation: operation.operation,
            entityType: operation.entityType,
            entityId: operation.entityId,
            data: Value(operation.data),
            createdAt: operation.createdAt,
          ),
        );
  }

  /// Get pending operations
  Future<List<SyncQueueData>> getPendingOperations() async {
    return await (_database.select(_database.syncQueue)
          ..where((tbl) => tbl.synced.equals(false))
          ..orderBy([(tbl) => OrderingTerm.asc(tbl.createdAt)]))
        .get();
  }

  /// Mark operation as synced
  Future<void> markAsSynced(int id) async {
    await (_database.update(_database.syncQueue)
          ..where((tbl) => tbl.id.equals(id)))
        .write(
      SyncQueueCompanion(
        synced: const Value(true),
        syncedAt: Value(DateTime.now()),
      ),
    );
    _logger.d('Marked operation $id as synced');
  }

  /// Clear synced operations older than specified duration
  Future<void> clearOldSyncedOperations({Duration age = const Duration(days: 7)}) async {
    final cutoffDate = DateTime.now().subtract(age);
    
    await (_database.delete(_database.syncQueue)
          ..where((tbl) => 
              tbl.synced.equals(true) & 
              tbl.syncedAt.isSmallerThanValue(cutoffDate)))
        .go();
    
    _logger.d('Cleared synced operations older than $age');
  }

  /// Get sync queue count
  Future<int> getPendingCount() async {
    final query = _database.selectOnly(_database.syncQueue)
      ..addColumns([_database.syncQueue.id.count()])
      ..where(_database.syncQueue.synced.equals(false));
    
    final result = await query.getSingle();
    return result.read(_database.syncQueue.id.count()) ?? 0;
  }
}
