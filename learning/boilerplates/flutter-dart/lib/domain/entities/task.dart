/// Task entity representing a todo item
/// Contains business logic and validation rules
class Task {
  final String id;
  final String title;
  final String description;
  final TaskStatus status;
  final DateTime createdAt;
  final DateTime updatedAt;
  final DateTime? syncedAt;

  const Task({
    required this.id,
    required this.title,
    required this.description,
    required this.status,
    required this.createdAt,
    required this.updatedAt,
    this.syncedAt,
  });

  /// Validate task data
  void validate() {
    if (title.trim().isEmpty) {
      throw ArgumentError('Task title cannot be empty');
    }
    if (title.length > 200) {
      throw ArgumentError('Task title cannot exceed 200 characters');
    }
  }

  /// Create a completed copy of the task
  Task complete() {
    return copyWith(
      status: TaskStatus.completed,
      updatedAt: DateTime.now(),
    );
  }

  /// Create a pending copy of the task
  Task reopen() {
    return copyWith(
      status: TaskStatus.pending,
      updatedAt: DateTime.now(),
    );
  }

  /// Update task details
  Task update({required String title, required String description}) {
    final updated = copyWith(
      title: title,
      description: description,
      updatedAt: DateTime.now(),
    );
    updated.validate();
    return updated;
  }

  /// Check if task needs sync
  bool needsSync() {
    return syncedAt == null || updatedAt.isAfter(syncedAt!);
  }

  /// Mark task as synced
  Task markSynced() {
    return copyWith(syncedAt: DateTime.now());
  }

  /// Create a copy with updated fields
  Task copyWith({
    String? id,
    String? title,
    String? description,
    TaskStatus? status,
    DateTime? createdAt,
    DateTime? updatedAt,
    DateTime? syncedAt,
  }) {
    return Task(
      id: id ?? this.id,
      title: title ?? this.title,
      description: description ?? this.description,
      status: status ?? this.status,
      createdAt: createdAt ?? this.createdAt,
      updatedAt: updatedAt ?? this.updatedAt,
      syncedAt: syncedAt ?? this.syncedAt,
    );
  }

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is Task && runtimeType == other.runtimeType && id == other.id;

  @override
  int get hashCode => id.hashCode;

  @override
  String toString() {
    return 'Task{id: $id, title: $title, status: $status}';
  }
}

/// Task status enum
enum TaskStatus {
  pending,
  completed;

  String get displayName {
    switch (this) {
      case TaskStatus.pending:
        return 'Pending';
      case TaskStatus.completed:
        return 'Completed';
    }
  }
}
