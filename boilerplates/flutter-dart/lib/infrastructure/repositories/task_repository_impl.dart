import 'package:drift/drift.dart' as drift;
import '../../domain/entities/task.dart' as domain;
import '../../domain/repositories/task_repository.dart';
import '../database/database.dart';

/// Task repository implementation using Drift
class TaskRepositoryImpl implements TaskRepository {
  final AppDatabase _database;

  TaskRepositoryImpl(this._database);

  @override
  Future<List<domain.Task>> getAll() async {
    final tasks = await _database.getAllTasks();
    return tasks.map(_toDomain).toList();
  }

  @override
  Future<domain.Task?> getById(String id) async {
    final task = await _database.getTaskById(id);
    return task != null ? _toDomain(task) : null;
  }

  @override
  Future<List<domain.Task>> getUnsyncedTasks() async {
    final tasks = await _database.getUnsyncedTasks();
    return tasks.map(_toDomain).toList();
  }

  @override
  Future<void> save(domain.Task task) async {
    await _database.upsertTask(_toData(task));
  }

  @override
  Future<void> delete(String id) async {
    await _database.deleteTask(id);
  }

  @override
  Future<void> clear() async {
    await _database.clearTasks();
  }

  @override
  Stream<List<domain.Task>> watchAll() {
    return _database.watchAllTasks().map(
          (tasks) => tasks.map(_toDomain).toList(),
        );
  }

  @override
  Stream<domain.Task?> watchById(String id) {
    return _database.watchTaskById(id).map(
          (task) => task != null ? _toDomain(task) : null,
        );
  }

  /// Convert domain entity to data model
  Task _toData(domain.Task task) {
    return Task(
      id: task.id,
      title: task.title,
      description: task.description,
      status: task.status.name,
      createdAt: task.createdAt,
      updatedAt: task.updatedAt,
      syncedAt: drift.Value(task.syncedAt),
    );
  }

  /// Convert data model to domain entity
  domain.Task _toDomain(Task data) {
    return domain.Task(
      id: data.id,
      title: data.title,
      description: data.description,
      status: domain.TaskStatus.values.firstWhere(
        (s) => s.name == data.status,
        orElse: () => domain.TaskStatus.pending,
      ),
      createdAt: data.createdAt,
      updatedAt: data.updatedAt,
      syncedAt: data.syncedAt,
    );
  }
}
