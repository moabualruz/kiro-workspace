import { Task } from '../../domain/entities/Task';
import { generateTaskId } from '../../domain/value-objects/TaskId';
import type { ITaskRepository } from '../../domain/repositories/ITaskRepository';
import { syncEngine } from '../../infrastructure/sync/SyncEngine';

/**
 * Create task use case
 */
export class CreateTaskUseCase {
  constructor(private taskRepository: ITaskRepository) {}

  async execute(title: string, description: string): Promise<Task> {
    const task = new Task(
      generateTaskId(),
      title,
      description,
      'pending',
      new Date(),
      new Date()
    );

    await this.taskRepository.save(task);

    // Queue for sync
    await syncEngine.queueOperation('create', 'task', task.id, task.toJSON());

    return task;
  }
}
