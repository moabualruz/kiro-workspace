import type { Task } from '../entities/Task';
import type { TaskId } from '../value-objects/TaskId';

/**
 * Task repository interface (port)
 * Defines operations for task persistence
 */
export interface ITaskRepository {
  /**
   * Get all tasks
   */
  getAll(): Promise<Task[]>;

  /**
   * Get task by ID
   */
  getById(id: TaskId): Promise<Task | null>;

  /**
   * Get tasks that need sync
   */
  getUnsyncedTasks(): Promise<Task[]>;

  /**
   * Save task (create or update)
   */
  save(task: Task): Promise<void>;

  /**
   * Delete task
   */
  delete(id: TaskId): Promise<void>;

  /**
   * Clear all tasks
   */
  clear(): Promise<void>;
}
