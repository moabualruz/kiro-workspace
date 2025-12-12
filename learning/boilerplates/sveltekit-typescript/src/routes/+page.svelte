<script lang="ts">
  import { onMount } from 'svelte';
  import { tasks, loadTasks, createTask, deleteTask, toggleTaskStatus } from '../application/state/taskStore';
  import TaskList from '../presentation/components/TaskList.svelte';
  import TaskForm from '../presentation/components/TaskForm.svelte';

  onMount(async () => {
    await loadTasks();
  });

  async function handleCreateTask(event: CustomEvent<{ title: string; description: string }>) {
    const { title, description } = event.detail;
    await createTask(title, description);
  }

  async function handleDeleteTask(event: CustomEvent<{ id: string }>) {
    await deleteTask(event.detail.id);
  }

  async function handleToggleStatus(event: CustomEvent<{ id: string }>) {
    await toggleTaskStatus(event.detail.id);
  }
</script>

<div class="page">
  <section class="create-section">
    <h2>Create New Task</h2>
    <TaskForm on:submit={handleCreateTask} />
  </section>

  <section class="tasks-section">
    <h2>Tasks ({$tasks.length})</h2>
    <TaskList 
      tasks={$tasks} 
      on:delete={handleDeleteTask}
      on:toggle={handleToggleStatus}
    />
  </section>
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 2rem;
  }

  section {
    background: white;
    padding: 1.5rem;
    border-radius: 8px;
    box-shadow: 0 2px 4px rgba(0, 0, 0, 0.1);
  }

  h2 {
    margin-top: 0;
    margin-bottom: 1rem;
    color: var(--color-text-primary);
  }
</style>
