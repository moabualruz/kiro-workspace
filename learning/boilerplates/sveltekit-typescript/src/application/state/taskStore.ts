import { writable, derived } from 'svelte/store';
import type { Task } from '../../domain/entities/Task';
import { TaskRepository } from '../../infrastructure/repositories/TaskRepository';
import { CreateTaskUseCase } from '../use-cases/CreateTaskUseCase';
import { GetAllTasksUseCase } from '../use-cases/GetAllTasksUseCase';
import { UpdateTaskUseCase } from '../use-cases/UpdateTaskUseCase';
import { DeleteTaskUseCase } from '../use-cases/DeleteTaskUseCase';
import { ToggleTaskStatusUseCase } from '../use-cases/ToggleTaskStatusUseCase';

// Repository instance
const taskRepository = new TaskRepository();

// Use cases
const createTaskUseCase = new CreateTaskUseCase(taskRepository);
const getAllTasksUseCase = new GetAllTasksUseCase(taskRepository);
const updateTaskUseCase = new UpdateTaskUseCase(taskRepository);
const deleteTaskUseCase = new DeleteTaskUseCase(taskRepository);
const toggleTaskStatusUseCase = new ToggleTaskStatusUseCase(taskRepository);

// Store for tasks
export const tasks = writable<Task[]>([]);

// Derived stores
export const pendingTasks = derived(tasks, ($tasks) =>
  $tasks.filter((task) => task.status === 'pending')
);

export const completedTasks = derived(tasks, ($tasks) =>
  $tasks.filter((task) => task.status === 'completed')
);

/**
 * Load all tasks from storage
 */
export async function loadTasks(): Promise<void> {
  const allTasks = await getAllTasksUseCase.execute();
  tasks.set(allTasks);
}

/**
 * Create a new task
 */
export async function createTask(title: string, description: string): Promise<void> {
  await createTaskUseCase.execute(title, description);
  await loadTasks();
}

/**
 * Update a task
 */
export async function updateTask(id: string, title: string, description: string): Promise<void> {
  await updateTaskUseCase.execute(id, title, description);
  await loadTasks();
}

/**
 * Delete a task
 */
export async function deleteTask(id: string): Promise<void> {
  await deleteTaskUseCase.execute(id);
  await loadTasks();
}

/**
 * Toggle task status
 */
export async function toggleTaskStatus(id: string): Promise<void> {
  await toggleTaskStatusUseCase.execute(id);
  await loadTasks();
}
