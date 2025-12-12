import 'package:drift/drift.dart';
import 'package:drift_flutter/drift_flutter.dart';

part 'database.g.dart';

/// Task table definition
class Tasks extends Table {
  TextColumn get id => text()();
  TextColumn get title => text().withLength(min: 1, max: 200)();
  TextColumn get description => text()();
  TextColumn get status => text()();
  DateTimeColumn get createdAt => dateTime()();
  DateTimeColumn get updatedAt => dateTime()();
  DateTimeColumn get syncedAt => dateTime().nullable()();

  @override
  Set<Column> get primaryKey => {id};
}

/// Sync queue table for offline operations
class SyncQueue extends Table {
  IntColumn get id => integer().autoIncrement()();
  TextColumn get operation => text()(); // 'create', 'update', 'delete'
  TextColumn get entityType => text()(); // 'task'
  TextColumn get entityId => text()();
  TextColumn get data => text().nullable()(); // JSON data
  DateTimeColumn get timestamp => dateTime()();
  IntColumn get retryCount => integer().withDefault(const Constant(0))();
}

/// App database using Drift
@DriftDatabase(tables: [Tasks, SyncQueue])
class AppDatabase extends _$AppDatabase {
  AppDatabase([QueryExecutor? executor])
      : super(executor ?? _openConnection());

  @override
  int get schemaVersion => 1;

  static QueryExecutor _openConnection() {
    return driftDatabase(
      name: 'offline_first_app',
      native: const DriftNativeOptions(
        databaseDirectory: getApplicationSupportDirectory,
      ),
    );
  }

  /// Get all tasks
  Future<List<Task>> getAllTasks() => select(tasks).get();

  /// Get task by ID
  Future<Task?> getTaskById(String id) =>
      (select(tasks)..where((t) => t.id.equals(id))).getSingleOrNull();

  /// Get unsynced tasks
  Future<List<Task>> getUnsyncedTasks() => (select(tasks)
        ..where((t) =>
            t.syncedAt.isNull() | t.updatedAt.isBiggerThan(t.syncedAt)))
      .get();

  /// Insert or update task
  Future<void> upsertTask(Task task) =>
      into(tasks).insertOnConflictUpdate(task);

  /// Delete task
  Future<void> deleteTask(String id) =>
      (delete(tasks)..where((t) => t.id.equals(id))).go();

  /// Clear all tasks
  Future<void> clearTasks() => delete(tasks).go();

  /// Watch all tasks
  Stream<List<Task>> watchAllTasks() => select(tasks).watch();

  /// Watch task by ID
  Stream<Task?> watchTaskById(String id) =>
      (select(tasks)..where((t) => t.id.equals(id))).watchSingleOrNull();

  /// Add to sync queue
  Future<void> addToSyncQueue({
    required String operation,
    required String entityType,
    required String entityId,
    String? data,
  }) {
    return into(syncQueue).insert(
      SyncQueueCompanion.insert(
        operation: operation,
        entityType: entityType,
        entityId: entityId,
        data: Value(data),
        timestamp: DateTime.now(),
      ),
    );
  }

  /// Get all sync queue items
  Future<List<SyncQueueData>> getAllSyncQueueItems() =>
      (select(syncQueue)..orderBy([(t) => OrderingTerm.asc(t.timestamp)]))
          .get();

  /// Delete sync queue item
  Future<void> deleteSyncQueueItem(int id) =>
      (delete(syncQueue)..where((t) => t.id.equals(id))).go();

  /// Update sync queue retry count
  Future<void> updateSyncQueueRetryCount(int id, int retryCount) =>
      (update(syncQueue)..where((t) => t.id.equals(id)))
          .write(SyncQueueCompanion(retryCount: Value(retryCount)));

  /// Get sync queue count
  Future<int> getSyncQueueCount() async {
    final count = countAll();
    final query = selectOnly(syncQueue)..addColumns([count]);
    final result = await query.getSingle();
    return result.read(count) ?? 0;
  }

  /// Clear sync queue
  Future<void> clearSyncQueue() => delete(syncQueue).go();
}
