/**
 * Task ID value object
 * Represents a unique identifier for a task
 */
export type TaskId = string;

/**
 * Generate a new task ID
 */
export function generateTaskId(): TaskId {
  return `task_${Date.now()}_${Math.random().toString(36).substring(2, 9)}`;
}

/**
 * Validate task ID format
 */
export function isValidTaskId(id: unknown): id is TaskId {
  return typeof id === 'string' && id.length > 0;
}
