import '../../domain/entities/task.dart';
import '../../domain/repositories/task_repository.dart';

/// Get all tasks use case
class GetAllTasksUseCase {
  final TaskRepository _taskRepository;

  GetAllTasksUseCase(this._taskRepository);

  Future<List<Task>> execute() async {
    return await _taskRepository.getAll();
  }

  Stream<List<Task>> watch() {
    return _taskRepository.watchAll();
  }
}
