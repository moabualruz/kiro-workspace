import '../../domain/repositories/task_repository.dart';
import '../../infrastructure/sync/sync_engine.dart';

/// Toggle task status use case
class ToggleTaskStatusUseCase {
  final TaskRepository _taskRepository;
  final SyncEngine _syncEngine;

  ToggleTaskStatusUseCase(this._taskRepository, this._syncEngine);

  Future<void> execute(String id) async {
    final task = await _taskRepository.getById(id);

    if (task == null) {
      throw Exception('Task with id $id not found');
    }

    final updatedTask = task.status == TaskStatus.pending
        ? task.complete()
        : task.reopen();

    await _taskRepository.save(updatedTask);

    // Queue for sync
    await _syncEngine.queueOperation(
      operation: 'update',
      entityType: 'task',
      entityId: updatedTask.id,
      data: {
        'id': updatedTask.id,
        'status': updatedTask.status.name,
        'updatedAt': updatedTask.updatedAt.toIso8601String(),
      },
    );
  }
}
