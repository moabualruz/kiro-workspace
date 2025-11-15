import type { TaskId } from '../../domain/value-objects/TaskId';
import type { ITaskRepository } from '../../domain/repositories/ITaskRepository';
import { syncEngine } from '../../infrastructure/sync/SyncEngine';

/**
 * Delete task use case
 */
export class DeleteTaskUseCase {
  constructor(private taskRepository: ITaskRepository) {}

  async execute(id: TaskId): Promise<void> {
    await this.taskRepository.delete(id);

    // Queue for sync
    await syncEngine.queueOperation('delete', 'task', id, null);
  }
}
