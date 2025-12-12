/**
 * Task status value object
 * Represents the current state of a task
 */
export type TaskStatus = 'pending' | 'completed';

/**
 * Validate task status
 */
export function isValidTaskStatus(status: unknown): status is TaskStatus {
  return status === 'pending' || status === 'completed';
}
