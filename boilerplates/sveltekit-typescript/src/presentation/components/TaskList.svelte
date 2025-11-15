<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { Task } from '../../domain/entities/Task';
  import TaskItem from './TaskItem.svelte';

  export let tasks: Task[];

  const dispatch = createEventDispatcher<{
    delete: { id: string };
    toggle: { id: string };
  }>();

  function handleDelete(event: CustomEvent<{ id: string }>) {
    dispatch('delete', event.detail);
  }

  function handleToggle(event: CustomEvent<{ id: string }>) {
    dispatch('toggle', event.detail);
  }
</script>

<div class="task-list">
  {#if tasks.length === 0}
    <p class="empty-message">No tasks yet. Create one to get started!</p>
  {:else}
    {#each tasks as task (task.id)}
      <TaskItem 
        {task} 
        on:delete={handleDelete}
        on:toggle={handleToggle}
      />
    {/each}
  {/if}
</div>

<style>
  .task-list {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }

  .empty-message {
    text-align: center;
    color: var(--color-text-secondary);
    padding: 2rem;
  }
</style>
