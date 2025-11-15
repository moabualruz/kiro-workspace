# Dart/Flutter Style Guide

## Overview

This style guide provides comprehensive coding standards for Dart and Flutter development, covering mobile app development with offline-first architecture. It follows the official Dart style guide and Flutter best practices for 2024-2025.

## Philosophy

- **Clarity**: Write clear, readable code
- **Consistency**: Follow Dart conventions
- **Immutability**: Prefer immutable objects where possible
- **Reactive Programming**: Use streams and state management effectively
- **Widget Composition**: Build UIs through composition

## Naming Conventions

### General Rules

- Use **lowerCamelCase** for variables, functions, parameters, and named parameters
- Use **UpperCamelCase** for classes, enums, typedefs, and type parameters
- Use **lowercase_with_underscores** for libraries, packages, directories, and source files
- Use **lowerCamelCase** for constant names
- Prefix private members with underscore `_`

### Examples

```dart
// ✅ Good
class UserRepository {
  static const maxRetryAttempts = 3;
  final Database _database;

  Future<User?> findById(String id) async {
    // implementation
  }
}

// File names
user_repository.dart
create_user_request.dart

// ❌ Bad
class user_repository {
  static const MAX_RETRY_ATTEMPTS = 3;

  Future<User?> FindById(String id) async {
    // implementation
  }
}
```

## Type System

### Always Specify Types

```dart
// ✅ Good - explicit types
final String userName = 'John Doe';
final List<User> users = [];
final Map<String, int> scores = {};

Future<User?> findUser(String id) async {
  // implementation
}

// ❌ Bad - var without clear type
var userName = 'John Doe';
var users = [];
```

### Null Safety

```dart
// ✅ Good - null safety
String? findUserEmail(String id) {
  final user = repository.findById(id);
  return user?.email;
}

// ✅ Good - null-aware operators
final email = user?.email ?? 'unknown@example.com';
final length = user?.email?.length ?? 0;

// ✅ Good - null assertion only when certain
final email = user!.email; // Only if you're certain user is not null

// ❌ Bad - unnecessary null checks
if (user != null) {
  if (user.email != null) {
    print(user.email);
  }
}

// ✅ Good - cascade null-aware
user
  ?..updateName('John')
  ..updateEmail('john@example.com');
```

## Flutter Widget Patterns

### StatelessWidget

```dart
// ✅ Good - StatelessWidget for static UI
class UserCard extends StatelessWidget {
  const UserCard({
    required this.user,
    this.onTap,
    super.key,
  });

  final User user;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    return Card(
      child: ListTile(
        title: Text(user.name),
        subtitle: Text(user.email),
        onTap: onTap,
      ),
    );
  }
}
```

### StatefulWidget

```dart
// ✅ Good - StatefulWidget for dynamic UI
class TaskForm extends StatefulWidget {
  const TaskForm({
    required this.onSubmit,
    super.key,
  });

  final void Function(CreateTaskRequest) onSubmit;

  @override
  State<TaskForm> createState() => _TaskFormState();
}

class _TaskFormState extends State<TaskForm> {
  final _formKey = GlobalKey<FormState>();
  final _titleController = TextEditingController();

  @override
  void dispose() {
    _titleController.dispose();
    super.dispose();
  }

  void _handleSubmit() {
    if (_formKey.currentState!.validate()) {
      widget.onSubmit(
        CreateTaskRequest(title: _titleController.text),
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    return Form(
      key: _formKey,
      child: Column(
        children: [
          TextFormField(
            controller: _titleController,
            decoration: const InputDecoration(labelText: 'Title'),
            validator: (value) {
              if (value == null || value.isEmpty) {
                return 'Please enter a title';
              }
              return null;
            },
          ),
          ElevatedButton(
            onPressed: _handleSubmit,
            child: const Text('Submit'),
          ),
        ],
      ),
    );
  }
}
```

## State Management with Riverpod

### Providers

```dart
// ✅ Good - providers for dependency injection
final databaseProvider = Provider<Database>((ref) {
  return Database();
});

final taskRepositoryProvider = Provider<TaskRepository>((ref) {
  final database = ref.watch(databaseProvider);
  return TaskRepository(database);
});

final taskServiceProvider = Provider<TaskService>((ref) {
  final repository = ref.watch(taskRepositoryProvider);
  return TaskService(repository);
});
```

### StateNotifier

```dart
// ✅ Good - StateNotifier for complex state
class TaskListNotifier extends StateNotifier<AsyncValue<List<Task>>> {
  TaskListNotifier(this._taskService) : super(const AsyncValue.loading()) {
    loadTasks();
  }

  final TaskService _taskService;

  Future<void> loadTasks() async {
    state = const AsyncValue.loading();
    try {
      final tasks = await _taskService.getTasks();
      state = AsyncValue.data(tasks);
    } catch (error, stackTrace) {
      state = AsyncValue.error(error, stackTrace);
    }
  }

  Future<void> addTask(CreateTaskRequest request) async {
    try {
      await _taskService.createTask(request);
      await loadTasks();
    } catch (error, stackTrace) {
      state = AsyncValue.error(error, stackTrace);
    }
  }
}

final taskListProvider =
    StateNotifierProvider<TaskListNotifier, AsyncValue<List<Task>>>((ref) {
  final taskService = ref.watch(taskServiceProvider);
  return TaskListNotifier(taskService);
});
```

### Consumer Widgets

```dart
// ✅ Good - Consumer for reactive UI
class TaskListScreen extends ConsumerWidget {
  const TaskListScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final tasksAsync = ref.watch(taskListProvider);

    return Scaffold(
      appBar: AppBar(title: const Text('Tasks')),
      body: tasksAsync.when(
        data: (tasks) => ListView.builder(
          itemCount: tasks.length,
          itemBuilder: (context, index) {
            return TaskItem(task: tasks[index]);
          },
        ),
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (error, stack) => Center(
          child: Text('Error: $error'),
        ),
      ),
      floatingActionButton: FloatingActionButton(
        onPressed: () => _showAddTaskDialog(context, ref),
        child: const Icon(Icons.add),
      ),
    );
  }

  void _showAddTaskDialog(BuildContext context, WidgetRef ref) {
    // implementation
  }
}
```

## Offline-First Patterns

### Local Storage with Drift

```dart
// ✅ Good - Drift database
@DriftDatabase(tables: [Tasks])
class AppDatabase extends _$AppDatabase {
  AppDatabase() : super(_openConnection());

  @override
  int get schemaVersion => 1;

  Future<List<Task>> getAllTasks() => select(tasks).get();

  Future<Task?> getTaskById(String id) =>
      (select(tasks)..where((t) => t.id.equals(id))).getSingleOrNull();

  Future<int> insertTask(TasksCompanion task) =>
      into(tasks).insert(task);

  Future<bool> updateTask(TasksCompanion task) =>
      update(tasks).replace(task);

  Future<int> deleteTask(String id) =>
      (delete(tasks)..where((t) => t.id.equals(id))).go();
}

static LazyDatabase _openConnection() {
  return LazyDatabase(() async {
    final dbFolder = await getApplicationDocumentsDirectory();
    final file = File(path.join(dbFolder.path, 'app.db'));
    return NativeDatabase(file);
  });
}
```

### Sync Engine

```dart
// ✅ Good - sync engine
class SyncEngine {
  SyncEngine(this._repository, this._apiClient);

  final TaskRepository _repository;
  final ApiClient _apiClient;

  Future<void> sync() async {
    // Pull changes from server
    final serverTasks = await _apiClient.getTasks();
    for (final task in serverTasks) {
      await _repository.upsert(task);
    }

    // Push local changes
    final pendingTasks = await _repository.getPendingSync();
    for (final task in pendingTasks) {
      try {
        await _apiClient.syncTask(task);
        await _repository.markSynced(task.id);
      } catch (e) {
        // Handle sync error
      }
    }
  }
}
```

## Async Programming

### Future and async/await

```dart
// ✅ Good - async/await
Future<User> fetchUser(String id) async {
  final response = await http.get(Uri.parse('/api/users/$id'));
  if (response.statusCode == 200) {
    return User.fromJson(jsonDecode(response.body));
  }
  throw Exception('Failed to load user');
}

// ✅ Good - Future.wait for concurrent operations
Future<UserData> fetchUserData(String userId) async {
  final results = await Future.wait([
    fetchProfile(userId),
    fetchSettings(userId),
    fetchPreferences(userId),
  ]);

  return UserData(
    profile: results[0] as Profile,
    settings: results[1] as Settings,
    preferences: results[2] as Preferences,
  );
}
```

### Streams

```dart
// ✅ Good - streams for reactive data
Stream<List<Task>> watchTasks() {
  return _database.select(_database.tasks).watch();
}

// ✅ Good - stream transformations
Stream<List<Task>> watchActiveTasks() {
  return watchTasks()
      .map((tasks) => tasks.where((t) => t.isActive).toList());
}

// ✅ Good - StreamBuilder
class TaskListWidget extends StatelessWidget {
  const TaskListWidget({super.key});

  @override
  Widget build(BuildContext context) {
    return StreamBuilder<List<Task>>(
      stream: taskService.watchTasks(),
      builder: (context, snapshot) {
        if (snapshot.hasError) {
          return Text('Error: ${snapshot.error}');
        }

        if (!snapshot.hasData) {
          return const CircularProgressIndicator();
        }

        final tasks = snapshot.data!;
        return ListView.builder(
          itemCount: tasks.length,
          itemBuilder: (context, index) {
            return TaskItem(task: tasks[index]);
          },
        );
      },
    );
  }
}
```

## Error Handling

### Try-Catch

```dart
// ✅ Good - specific exception handling
Future<User> createUser(CreateUserRequest request) async {
  try {
    final user = await _apiClient.createUser(request);
    await _repository.save(user);
    return user;
  } on DuplicateEmailException catch (e) {
    throw UserException('Email already exists: ${e.email}');
  } on NetworkException catch (e) {
    throw UserException('Network error: ${e.message}');
  } catch (e) {
    throw UserException('Failed to create user: $e');
  }
}
```

## Testing

### Unit Tests

```dart
// ✅ Good - unit tests
void main() {
  group('TaskService', () {
    late TaskService taskService;
    late MockTaskRepository mockRepository;

    setUp(() {
      mockRepository = MockTaskRepository();
      taskService = TaskService(mockRepository);
    });

    test('should create task when valid data provided', () async {
      // Arrange
      final request = CreateTaskRequest(title: 'Test Task');
      when(() => mockRepository.save(any()))
          .thenAnswer((_) async => Task(id: '1', title: 'Test Task'));

      // Act
      final task = await taskService.createTask(request);

      // Assert
      expect(task.title, equals('Test Task'));
      verify(() => mockRepository.save(any())).called(1);
    });

    test('should throw exception when title is empty', () async {
      // Arrange
      final request = CreateTaskRequest(title: '');

      // Act & Assert
      expect(
        () => taskService.createTask(request),
        throwsA(isA<ValidationException>()),
      );
    });
  });
}
```

### Widget Tests

```dart
// ✅ Good - widget tests
void main() {
  testWidgets('TaskItem displays task title', (tester) async {
    // Arrange
    final task = Task(id: '1', title: 'Test Task');

    // Act
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: TaskItem(task: task),
        ),
      ),
    );

    // Assert
    expect(find.text('Test Task'), findsOneWidget);
  });

  testWidgets('TaskItem calls onTap when tapped', (tester) async {
    // Arrange
    final task = Task(id: '1', title: 'Test Task');
    var tapped = false;

    // Act
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: TaskItem(
            task: task,
            onTap: () => tapped = true,
          ),
        ),
      ),
    );

    await tester.tap(find.byType(TaskItem));
    await tester.pump();

    // Assert
    expect(tapped, isTrue);
  });
}
```

## Documentation

### Doc Comments

```dart
/// Represents a user in the system.
///
/// A user has a unique [id], [email], and [name].
class User {
  /// Creates a new user.
  ///
  /// The [email] must be a valid email address.
  /// The [name] must not be empty.
  User({
    required this.id,
    required this.email,
    required this.name,
  });

  /// The unique identifier for this user.
  final String id;

  /// The user's email address.
  final String email;

  /// The user's full name.
  final String name;
}

/// Creates a new user in the system.
///
/// Returns the created [User] or throws a [ValidationException]
/// if the email format is invalid.
///
/// Example:
/// ```dart
/// final user = await createUser(
///   CreateUserRequest(
///     email: 'user@example.com',
///     name: 'John Doe',
///   ),
/// );
/// ```
Future<User> createUser(CreateUserRequest request) async {
  // implementation
}
```

## Formatting

### dart format

Always use `dart format`:

```bash
# Format all files
dart format .

# Check formatting
dart format --output=none --set-exit-if-changed .
```

### Line Length

- Maximum line length: **80 characters** (dart format default)

## Tooling

### dart analyze

```bash
# Analyze code
dart analyze

# Fix issues
dart fix --apply
```

### analysis_options.yaml

```yaml
include: package:flutter_lints/flutter.yaml

linter:
  rules:
    - always_declare_return_types
    - always_require_non_null_named_parameters
    - avoid_print
    - prefer_const_constructors
    - prefer_const_declarations
    - prefer_final_fields
    - prefer_final_locals
    - sort_constructors_first
    - sort_unnamed_constructors_first
    - use_key_in_widget_constructors
```

## Summary

- Follow Dart style guide and use dart format
- Leverage null safety features
- Use Riverpod for state management
- Implement offline-first with Drift
- Write comprehensive tests (unit and widget)
- Use dart analyze for code quality
- Document public APIs with doc comments
- Prefer immutability and const constructors

