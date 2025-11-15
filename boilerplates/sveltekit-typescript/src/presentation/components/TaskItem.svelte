<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { Task } from '../../domain/entities/Task';

  export let task: Task;

  const dispatch = createEventDispatcher<{
    delete: { id: string };
    toggle: { id: string };
  }>();

  function handleToggle() {
    dispatch('toggle', { id: task.id });
  }

  function handleDelete() {
    if (confirm('Are you sure you want to delete this task?')) {
      dispatch('delete', { id: task.id });
    }
  }
</script>

<div class="task-item" class:completed={task.status === 'completed'}>
  <div class="task-content">
    <input
      type="checkbox"
      checked={task.status === 'completed'}
      on:change={handleToggle}
    />
    <div class="task-details">
      <h3>{task.title}</h3>
      {#if task.description}
        <p>{task.description}</p>
      {/if}
      <div class="task-meta">
        <span class="status-badge" class:completed={task.status === 'completed'}>
          {task.status}
        </span>
        {#if task.needsSync()}
          <span class="sync-badge">Pending sync</span>
        {/if}
      </div>
    </div>
  </div>
  <button class="btn-delete" on:click={handleDelete}>Delete</button>
</div>

<style>
  .task-item {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    padding: 1rem;
    border: 1px solid var(--color-border);
    border-radius: 4px;
    background: white;
    transition: all 0.2s;
  }

  .task-item:hover {
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
  }

  .task-item.completed {
    opacity: 0.7;
  }

  .task-content {
    display: flex;
    gap: 1rem;
    flex: 1;
  }

  input[type='checkbox'] {
    margin-top: 0.25rem;
    width: 1.25rem;
    height: 1.25rem;
    cursor: pointer;
  }

  .task-details {
    flex: 1;
  }

  h3 {
    margin: 0 0 0.5rem 0;
    font-size: 1.1rem;
    color: var(--color-text-primary);
  }

  .task-item.completed h3 {
    text-decoration: line-through;
  }

  p {
    margin: 0 0 0.5rem 0;
    color: var(--color-text-secondary);
  }

  .task-meta {
    display: flex;
    gap: 0.5rem;
    flex-wrap: wrap;
  }

  .status-badge,
  .sync-badge {
    padding: 0.25rem 0.5rem;
    border-radius: 4px;
    font-size: 0.75rem;
    font-weight: 500;
    text-transform: uppercase;
  }

  .status-badge {
    background-color: var(--color-warning-light);
    color: var(--color-warning-dark);
  }

  .status-badge.completed {
    background-color: var(--color-success-light);
    color: var(--color-success-dark);
  }

  .sync-badge {
    background-color: var(--color-info-light);
    color: var(--color-info-dark);
  }

  .btn-delete {
    padding: 0.5rem 1rem;
    background-color: var(--color-danger);
    color: white;
    border: none;
    border-radius: 4px;
    font-size: 0.875rem;
    cursor: pointer;
    transition: background-color 0.2s;
  }

  .btn-delete:hover {
    background-color: var(--color-danger-dark);
  }
</style>
