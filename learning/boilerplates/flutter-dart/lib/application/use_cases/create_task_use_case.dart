import 'package:uuid/uuid.dart';
import '../../domain/entities/task.dart';
import '../../domain/repositories/task_repository.dart';
import '../../infrastructure/sync/sync_engine.dart';

/// Create task use case
class CreateTaskUseCase {
  final TaskRepository _taskRepository;
  final SyncEngine _syncEngine;
  final Uuid _uuid = const Uuid();

  CreateTaskUseCase(this._taskRepository, this._syncEngine);

  Future<Task> execute({
    required String title,
    required String description,
  }) async {
    final now = DateTime.now();
    final task = Task(
      id: _uuid.v4(),
      title: title,
      description: description,
      status: TaskStatus.pending,
      createdAt: now,
      updatedAt: now,
    );

    task.validate();

    await _taskRepository.save(task);

    // Queue for sync
    await _syncEngine.queueOperation(
      operation: 'create',
      entityType: 'task',
      entityId: task.id,
      data: {
        'id': task.id,
        'title': task.title,
        'description': task.description,
        'status': task.status.name,
        'createdAt': task.createdAt.toIso8601String(),
        'updatedAt': task.updatedAt.toIso8601String(),
      },
    );

    return task;
  }
}
