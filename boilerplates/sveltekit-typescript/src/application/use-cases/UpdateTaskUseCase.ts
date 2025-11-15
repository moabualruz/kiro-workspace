import type { TaskId } from '../../domain/value-objects/TaskId';
import type { ITaskRepository } from '../../domain/repositories/ITaskRepository';
import { syncEngine } from '../../infrastructure/sync/SyncEngine';

/**
 * Update task use case
 */
export class UpdateTaskUseCase {
  constructor(private taskRepository: ITaskRepository) {}

  async execute(id: TaskId, title: string, description: string): Promise<void> {
    const task = await this.taskRepository.getById(id);
    
    if (!task) {
      throw new Error(`Task with id ${id} not found`);
    }

    task.update(title, description);
    await this.taskRepository.save(task);

    // Queue for sync
    await syncEngine.queueOperation('update', 'task', task.id, task.toJSON());
  }
}
