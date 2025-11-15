import '../../domain/repositories/task_repository.dart';
import '../../infrastructure/sync/sync_engine.dart';

/// Update task use case
class UpdateTaskUseCase {
  final TaskRepository _taskRepository;
  final SyncEngine _syncEngine;

  UpdateTaskUseCase(this._taskRepository, this._syncEngine);

  Future<void> execute({
    required String id,
    required String title,
    required String description,
  }) async {
    final task = await _taskRepository.getById(id);

    if (task == null) {
      throw Exception('Task with id $id not found');
    }

    final updatedTask = task.update(title: title, description: description);
    await _taskRepository.save(updatedTask);

    // Queue for sync
    await _syncEngine.queueOperation(
      operation: 'update',
      entityType: 'task',
      entityId: updatedTask.id,
      data: {
        'id': updatedTask.id,
        'title': updatedTask.title,
        'description': updatedTask.description,
        'status': updatedTask.status.name,
        'updatedAt': updatedTask.updatedAt.toIso8601String(),
      },
    );
  }
}
