import type { ITaskRepository } from '../../domain/repositories/ITaskRepository';
import type { Task } from '../../domain/entities/Task';
import type { TaskId } from '../../domain/value-objects/TaskId';
import { db, type TaskData } from '../storage/Database';

/**
 * Task repository implementation using IndexedDB
 */
export class TaskRepository implements ITaskRepository {
  async getAll(): Promise<Task[]> {
    const tasks = await db.tasks.toArray();
    return tasks.map(this.toDomain);
  }

  async getById(id: TaskId): Promise<Task | null> {
    const task = await db.tasks.get(id);
    return task ? this.toDomain(task) : null;
  }

  async getUnsyncedTasks(): Promise<Task[]> {
    const tasks = await db.tasks
      .filter((task) => {
        if (task.syncedAt === null) return true;
        return new Date(task.updatedAt) > new Date(task.syncedAt);
      })
      .toArray();
    return tasks.map(this.toDomain);
  }

  async save(task: Task): Promise<void> {
    await db.tasks.put(this.toData(task));
  }

  async delete(id: TaskId): Promise<void> {
    await db.tasks.delete(id);
  }

  async clear(): Promise<void> {
    await db.tasks.clear();
  }

  /**
   * Convert domain entity to data model
   */
  private toData(task: Task): TaskData {
    return {
      id: task.id,
      title: task.title,
      description: task.description,
      status: task.status,
      createdAt: task.createdAt.toISOString(),
      updatedAt: task.updatedAt.toISOString(),
      syncedAt: task.syncedAt?.toISOString() ?? null
    };
  }

  /**
   * Convert data model to domain entity
   */
  private toDomain(data: TaskData): Task {
    const TaskClass = require('../../domain/entities/Task').Task;
    return new TaskClass(
      data.id,
      data.title,
      data.description,
      data.status,
      new Date(data.createdAt),
      new Date(data.updatedAt),
      data.syncedAt ? new Date(data.syncedAt) : null
    );
  }
}
