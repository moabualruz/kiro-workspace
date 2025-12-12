import 'package:flutter_test/flutter_test.dart';
import 'package:flutter_offline_first_app/domain/entities/task.dart';

void main() {
  group('Task Entity', () {
    test('should create a task with valid data', () {
      final task = Task(
        id: 'task_1',
        title: 'Test Task',
        description: 'Test Description',
        status: TaskStatus.pending,
        createdAt: DateTime.now(),
        updatedAt: DateTime.now(),
      );

      expect(task.id, 'task_1');
      expect(task.title, 'Test Task');
      expect(task.status, TaskStatus.pending);
    });

    test('should throw error for empty title', () {
      final task = Task(
        id: 'task_1',
        title: '',
        description: 'Description',
        status: TaskStatus.pending,
        createdAt: DateTime.now(),
        updatedAt: DateTime.now(),
      );

      expect(() => task.validate(), throwsArgumentError);
    });

    test('should throw error for title exceeding 200 characters', () {
      final longTitle = 'a' * 201;
      final task = Task(
        id: 'task_1',
        title: longTitle,
        description: 'Description',
        status: TaskStatus.pending,
        createdAt: DateTime.now(),
        updatedAt: DateTime.now(),
      );

      expect(() => task.validate(), throwsArgumentError);
    });

    test('should complete a task', () {
      final task = Task(
        id: 'task_1',
        title: 'Test Task',
        description: 'Description',
        status: TaskStatus.pending,
        createdAt: DateTime.now(),
        updatedAt: DateTime.now(),
      );

      final completed = task.complete();
      expect(completed.status, TaskStatus.completed);
    });

    test('should reopen a completed task', () {
      final task = Task(
        id: 'task_1',
        title: 'Test Task',
        description: 'Description',
        status: TaskStatus.completed,
        createdAt: DateTime.now(),
        updatedAt: DateTime.now(),
      );

      final reopened = task.reopen();
      expect(reopened.status, TaskStatus.pending);
    });

    test('should detect if task needs sync', () {
      final now = DateTime.now();
      final earlier = now.subtract(const Duration(seconds: 1));

      final task = Task(
        id: 'task_1',
        title: 'Test Task',
        description: 'Description',
        status: TaskStatus.pending,
        createdAt: earlier,
        updatedAt: now,
        syncedAt: earlier,
      );

      expect(task.needsSync(), true);
    });
  });
}
