import '../entities/task.dart';

/// Task repository interface (port)
/// Defines operations for task persistence
abstract class TaskRepository {
  /// Get all tasks
  Future<List<Task>> getAll();

  /// Get task by ID
  Future<Task?> getById(String id);

  /// Get tasks that need sync
  Future<List<Task>> getUnsyncedTasks();

  /// Save task (create or update)
  Future<void> save(Task task);

  /// Delete task
  Future<void> delete(String id);

  /// Clear all tasks
  Future<void> clear();

  /// Watch all tasks (stream)
  Stream<List<Task>> watchAll();

  /// Watch task by ID (stream)
  Stream<Task?> watchById(String id);
}
