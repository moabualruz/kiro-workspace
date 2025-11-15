import type { TaskId } from '../../domain/value-objects/TaskId';
import type { ITaskRepository } from '../../domain/repositories/ITaskRepository';
import { syncEngine } from '../../infrastructure/sync/SyncEngine';

/**
 * Toggle task status use case
 */
export class ToggleTaskStatusUseCase {
  constructor(private taskRepository: ITaskRepository) {}

  async execute(id: TaskId): Promise<void> {
    const task = await this.taskRepository.getById(id);
    
    if (!task) {
      throw new Error(`Task with id ${id} not found`);
    }

    if (task.status === 'pending') {
      task.complete();
    } else {
      task.reopen();
    }

    await this.taskRepository.save(task);

    // Queue for sync
    await syncEngine.queueOperation('update', 'task', task.id, task.toJSON());
  }
}
