# Flutter Dart Offline-First Boilerplate

A production-ready Flutter boilerplate with offline-first architecture, hexagonal design, and Drift (SQLite) for local storage.

## Features

- ✅ **Offline-First Architecture**: Works seamlessly without internet connection
- ✅ **Hexagonal Architecture**: Clean separation of concerns with domain, application, infrastructure, and presentation layers
- ✅ **Drift (SQLite)**: Local data persistence with type-safe queries
- ✅ **Sync Engine**: Automatic synchronization when online with queue management
- ✅ **Network Detection**: Real-time online/offline status monitoring using connectivity_plus
- ✅ **Riverpod**: Modern state management with dependency injection
- ✅ **Material 3**: Latest Material Design components
- ✅ **Type Safety**: Full Dart type safety throughout the application
- ✅ **Testing**: Unit test setup with flutter_test

## Architecture

```
lib/
├── domain/                      # Core business logic
│   ├── entities/               # Business entities with validation
│   └── repositories/           # Repository interfaces (ports)
├── application/                # Use cases and orchestration
│   ├── use_cases/             # Business use cases
│   └── providers/             # Riverpod providers
├── infrastructure/             # External concerns
│   ├── database/              # Drift database
│   ├── repositories/          # Repository implementations
│   └── sync/                  # Sync engine and network monitoring
└── presentation/               # UI layer
    ├── screens/               # App screens
    └── widgets/               # Reusable widgets
```

## Getting Started

### Prerequisites

- Flutter SDK 3.0.0 or higher
- Dart SDK 3.0.0 or higher

### Installation

```bash
# Get dependencies
flutter pub get

# Generate code (Drift database)
dart run build_runner build

# For development with watch mode
dart run build_runner watch
```

### Running the App

```bash
# Run on connected device/emulator
flutter run

# Run on specific device
flutter run -d <device_id>

# Run in release mode
flutter run --release
```

### Running Tests

```bash
# Run all tests
flutter test

# Run tests with coverage
flutter test --coverage

# Run specific test file
flutter test test/domain/entities/task_test.dart
```

## Usage

### Creating a New Entity

1. Define the entity in `lib/domain/entities/`
2. Define repository interface in `lib/domain/repositories/`
3. Add table definition in `lib/infrastructure/database/database.dart`
4. Implement repository in `lib/infrastructure/repositories/`
5. Create use cases in `lib/application/use_cases/`
6. Add providers in `lib/application/providers/providers.dart`

### Example: Task Entity

```dart
class Task {
  final String id;
  final String title;
  final TaskStatus status;
  final DateTime createdAt;
  final DateTime updatedAt;

  const Task({
    required this.id,
    required this.title,
    required this.status,
    required this.createdAt,
    required this.updatedAt,
  });

  Task complete() {
    return copyWith(
      status: TaskStatus.completed,
      updatedAt: DateTime.now(),
    );
  }
}
```

### Offline-First Workflow

1. **User Action**: User creates/updates/deletes data
2. **Local Storage**: Data saved immediately to Drift (SQLite)
3. **Sync Queue**: Operation queued for synchronization
4. **Network Detection**: Monitor online/offline status
5. **Auto Sync**: Automatically sync when connection restored
6. **Conflict Resolution**: Handle conflicts with server data

### Sync Engine

The sync engine automatically handles:

- Queuing operations when offline
- Retrying failed syncs (up to 3 attempts)
- Network state monitoring
- Background synchronization

```dart
// Queue an operation
await syncEngine.queueOperation(
  operation: 'create',
  entityType: 'task',
  entityId: taskId,
  data: taskData,
);

// Manual sync trigger
await syncEngine.sync();

// Get pending sync count
final count = await syncEngine.getPendingCount();
```

### Drift Database

```dart
// Define table
class Tasks extends Table {
  TextColumn get id => text()();
  TextColumn get title => text().withLength(min: 1, max: 200)();
  TextColumn get status => text()();
  DateTimeColumn get createdAt => dateTime()();
  DateTimeColumn get updatedAt => dateTime()();

  @override
  Set<Column> get primaryKey => {id};
}

// Use the database
await database.upsertTask(task);
final tasks = await database.getAllTasks();
```

### Riverpod State Management

```dart
// Define provider
final tasksStreamProvider = StreamProvider<List<Task>>((ref) {
  final useCase = ref.watch(getAllTasksUseCaseProvider);
  return useCase.watch();
});

// Use in widget
class MyWidget extends ConsumerWidget {
  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final tasksAsync = ref.watch(tasksStreamProvider);
    
    return tasksAsync.when(
      data: (tasks) => ListView(...),
      loading: () => CircularProgressIndicator(),
      error: (error, stack) => Text('Error: $error'),
    );
  }
}
```

## Project Structure Details

### Domain Layer

Contains pure business logic with no external dependencies:

- **Entities**: Objects with identity and lifecycle
- **Repository Interfaces**: Contracts for data access (ports)

### Application Layer

Orchestrates business logic and manages application state:

- **Use Cases**: Single-purpose business operations
- **Providers**: Riverpod providers for dependency injection and state

### Infrastructure Layer

Implements technical concerns:

- **Database**: Drift (SQLite) implementation
- **Repositories**: Concrete implementations of repository interfaces
- **Sync Engine**: Handles offline operations and synchronization
- **Network Monitor**: Detects online/offline status

### Presentation Layer

UI components and screens:

- **Screens**: Full-page views
- **Widgets**: Reusable UI components

## Configuration

### Database Schema

Modify `lib/infrastructure/database/database.dart` to add new tables:

```dart
class Users extends Table {
  TextColumn get id => text()();
  TextColumn get email => text()();
  TextColumn get name => text()();

  @override
  Set<Column> get primaryKey => {id};
}

@DriftDatabase(tables: [Tasks, Users, SyncQueue])
class AppDatabase extends _$AppDatabase {
  // ...
}
```

After modifying the schema, run:

```bash
dart run build_runner build --delete-conflicting-outputs
```

### Adding Dependencies

```bash
# Add a new package
flutter pub add package_name

# Add a dev dependency
flutter pub add --dev package_name
```

## Deployment

### Android

```bash
# Build APK
flutter build apk

# Build App Bundle
flutter build appbundle

# Install on device
flutter install
```

### iOS

```bash
# Build iOS app
flutter build ios

# Build IPA
flutter build ipa
```

### Web

```bash
# Build web app
flutter build web

# Serve locally
flutter run -d chrome
```

## Best Practices

### Domain Logic

- Keep business logic in domain entities
- Define clear repository interfaces
- Use value objects for immutable data

### State Management

- Use Riverpod providers for dependency injection
- Keep providers focused and single-purpose
- Use StreamProvider for reactive data

### Offline-First

- Always save to local storage first
- Queue operations for sync
- Handle network state changes
- Provide clear sync status to users

### Testing

- Test domain logic thoroughly
- Mock repository implementations
- Test use cases in isolation
- Test widget behavior with flutter_test

## Troubleshooting

### Drift Code Generation Issues

- Run `dart run build_runner clean`
- Then run `dart run build_runner build --delete-conflicting-outputs`
- Check for syntax errors in table definitions

### Network Detection Issues

- Ensure connectivity_plus permissions are set in AndroidManifest.xml and Info.plist
- Test on real devices for accurate network detection

### Sync Issues

- Check network status indicator
- Verify sync queue in database
- Check console for sync errors

## Resources

- [Flutter Documentation](https://flutter.dev/docs)
- [Drift Documentation](https://drift.simonbinder.eu/)
- [Riverpod Documentation](https://riverpod.dev/)
- [Connectivity Plus](https://pub.dev/packages/connectivity_plus)
- [Offline-First Patterns](https://developer.android.com/topic/architecture/data-layer/offline-first)

## License

MIT
