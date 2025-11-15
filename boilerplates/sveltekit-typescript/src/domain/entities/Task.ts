import type { TaskId } from '../value-objects/TaskId';
import type { TaskStatus } from '../value-objects/TaskStatus';

/**
 * Task entity representing a todo item
 * Contains business logic and validation rules
 */
export class Task {
  constructor(
    public readonly id: TaskId,
    public title: string,
    public description: string,
    public status: TaskStatus,
    public readonly createdAt: Date,
    public updatedAt: Date,
    public syncedAt: Date | null = null
  ) {
    this.validate();
  }

  /**
   * Validate task data
   */
  private validate(): void {
    if (!this.title || this.title.trim().length === 0) {
      throw new Error('Task title cannot be empty');
    }
    if (this.title.length > 200) {
      throw new Error('Task title cannot exceed 200 characters');
    }
  }

  /**
   * Mark task as completed
   */
  complete(): void {
    this.status = 'completed';
    this.updatedAt = new Date();
  }

  /**
   * Mark task as pending
   */
  reopen(): void {
    this.status = 'pending';
    this.updatedAt = new Date();
  }

  /**
   * Update task details
   */
  update(title: string, description: string): void {
    this.title = title;
    this.description = description;
    this.updatedAt = new Date();
    this.validate();
  }

  /**
   * Check if task needs sync
   */
  needsSync(): boolean {
    return this.syncedAt === null || this.updatedAt > this.syncedAt;
  }

  /**
   * Mark task as synced
   */
  markSynced(): void {
    this.syncedAt = new Date();
  }

  /**
   * Convert to plain object for storage
   */
  toJSON(): Record<string, unknown> {
    return {
      id: this.id,
      title: this.title,
      description: this.description,
      status: this.status,
      createdAt: this.createdAt.toISOString(),
      updatedAt: this.updatedAt.toISOString(),
      syncedAt: this.syncedAt?.toISOString() ?? null
    };
  }

  /**
   * Create from plain object
   */
  static fromJSON(data: Record<string, unknown>): Task {
    return new Task(
      data.id as TaskId,
      data.title as string,
      data.description as string,
      data.status as TaskStatus,
      new Date(data.createdAt as string),
      new Date(data.updatedAt as string),
      data.syncedAt ? new Date(data.syncedAt as string) : null
    );
  }
}
