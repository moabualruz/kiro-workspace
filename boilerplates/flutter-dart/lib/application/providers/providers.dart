import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../domain/entities/task.dart';
import '../../domain/repositories/task_repository.dart';
import '../../infrastructure/database/database.dart';
import '../../infrastructure/repositories/task_repository_impl.dart';
import '../../infrastructure/sync/network_monitor.dart';
import '../../infrastructure/sync/sync_engine.dart';
import '../use_cases/create_task_use_case.dart';
import '../use_cases/delete_task_use_case.dart';
import '../use_cases/get_all_tasks_use_case.dart';
import '../use_cases/toggle_task_status_use_case.dart';
import '../use_cases/update_task_use_case.dart';

// Database provider
final databaseProvider = Provider<AppDatabase>((ref) {
  return AppDatabase();
});

// Network monitor provider
final networkMonitorProvider = Provider<NetworkMonitor>((ref) {
  return NetworkMonitor();
});

// Sync engine provider
final syncEngineProvider = Provider<SyncEngine>((ref) {
  final database = ref.watch(databaseProvider);
  final networkMonitor = ref.watch(networkMonitorProvider);
  return SyncEngine(database, networkMonitor);
});

// Repository provider
final taskRepositoryProvider = Provider<TaskRepository>((ref) {
  final database = ref.watch(databaseProvider);
  return TaskRepositoryImpl(database);
});

// Use case providers
final createTaskUseCaseProvider = Provider<CreateTaskUseCase>((ref) {
  final repository = ref.watch(taskRepositoryProvider);
  final syncEngine = ref.watch(syncEngineProvider);
  return CreateTaskUseCase(repository, syncEngine);
});

final getAllTasksUseCaseProvider = Provider<GetAllTasksUseCase>((ref) {
  final repository = ref.watch(taskRepositoryProvider);
  return GetAllTasksUseCase(repository);
});

final updateTaskUseCaseProvider = Provider<UpdateTaskUseCase>((ref) {
  final repository = ref.watch(taskRepositoryProvider);
  final syncEngine = ref.watch(syncEngineProvider);
  return UpdateTaskUseCase(repository, syncEngine);
});

final deleteTaskUseCaseProvider = Provider<DeleteTaskUseCase>((ref) {
  final repository = ref.watch(taskRepositoryProvider);
  final syncEngine = ref.watch(syncEngineProvider);
  return DeleteTaskUseCase(repository, syncEngine);
});

final toggleTaskStatusUseCaseProvider =
    Provider<ToggleTaskStatusUseCase>((ref) {
  final repository = ref.watch(taskRepositoryProvider);
  final syncEngine = ref.watch(syncEngineProvider);
  return ToggleTaskStatusUseCase(repository, syncEngine);
});

// State providers
final tasksStreamProvider = StreamProvider<List<Task>>((ref) {
  final useCase = ref.watch(getAllTasksUseCaseProvider);
  return useCase.watch();
});

final pendingTasksProvider = Provider<List<Task>>((ref) {
  final tasks = ref.watch(tasksStreamProvider).value ?? [];
  return tasks.where((task) => task.status == TaskStatus.pending).toList();
});

final completedTasksProvider = Provider<List<Task>>((ref) {
  final tasks = ref.watch(tasksStreamProvider).value ?? [];
  return tasks.where((task) => task.status == TaskStatus.completed).toList();
});

// Network status provider
final isOnlineProvider = StreamProvider<bool>((ref) {
  final networkMonitor = ref.watch(networkMonitorProvider);
  return Stream.periodic(const Duration(seconds: 1), (_) => networkMonitor.isOnline);
});

// Pending sync count provider
final pendingSyncCountProvider = StreamProvider<int>((ref) async* {
  final syncEngine = ref.watch(syncEngineProvider);
  while (true) {
    yield await syncEngine.getPendingCount();
    await Future.delayed(const Duration(seconds: 5));
  }
});
