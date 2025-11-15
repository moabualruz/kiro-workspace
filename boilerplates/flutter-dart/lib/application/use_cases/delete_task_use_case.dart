import '../../domain/repositories/task_repository.dart';
import '../../infrastructure/sync/sync_engine.dart';

/// Delete task use case
class DeleteTaskUseCase {
  final TaskRepository _taskRepository;
  final SyncEngine _syncEngine;

  DeleteTaskUseCase(this._taskRepository, this._syncEngine);

  Future<void> execute(String id) async {
    await _taskRepository.delete(id);

    // Queue for sync
    await _syncEngine.queueOperation(
      operation: 'delete',
      entityType: 'task',
      entityId: id,
      data: null,
    );
  }
}
