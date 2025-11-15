import { describe, it, expect } from 'vitest';
import { Task } from './Task';

describe('Task Entity', () => {
  it('should create a task with valid data', () => {
    const task = new Task(
      'task_1',
      'Test Task',
      'Test Description',
      'pending',
      new Date(),
      new Date()
    );

    expect(task.id).toBe('task_1');
    expect(task.title).toBe('Test Task');
    expect(task.status).toBe('pending');
  });

  it('should throw error for empty title', () => {
    expect(() => {
      new Task('task_1', '', 'Description', 'pending', new Date(), new Date());
    }).toThrow('Task title cannot be empty');
  });

  it('should throw error for title exceeding 200 characters', () => {
    const longTitle = 'a'.repeat(201);
    expect(() => {
      new Task('task_1', longTitle, 'Description', 'pending', new Date(), new Date());
    }).toThrow('Task title cannot exceed 200 characters');
  });

  it('should complete a task', () => {
    const task = new Task(
      'task_1',
      'Test Task',
      'Description',
      'pending',
      new Date(),
      new Date()
    );

    task.complete();
    expect(task.status).toBe('completed');
  });

  it('should reopen a completed task', () => {
    const task = new Task(
      'task_1',
      'Test Task',
      'Description',
      'completed',
      new Date(),
      new Date()
    );

    task.reopen();
    expect(task.status).toBe('pending');
  });

  it('should detect if task needs sync', () => {
    const now = new Date();
    const earlier = new Date(now.getTime() - 1000);

    const task = new Task('task_1', 'Test Task', 'Description', 'pending', earlier, now, earlier);

    expect(task.needsSync()).toBe(true);
  });
});
