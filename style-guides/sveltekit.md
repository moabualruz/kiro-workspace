# SvelteKit Style Guide

## Overview

This style guide provides comprehensive coding standards for SvelteKit development with TypeScript, covering offline-first web applications. It follows Svelte conventions and modern web development best practices for 2024-2025.

## Philosophy

- **Reactivity**: Leverage Svelte's reactive declarations
- **Simplicity**: Write less code with Svelte's concise syntax
- **Type Safety**: Use TypeScript for better tooling
- **Progressive Enhancement**: Build apps that work without JavaScript
- **Offline-First**: Design for unreliable networks

## Naming Conventions

### General Rules

- Use **PascalCase** for component files (e.g., `UserCard.svelte`)
- Use **camelCase** for variables, functions, and stores
- Use **kebab-case** for route folders
- Use **SCREAMING_SNAKE_CASE** for constants
- Prefix stores with `$` when accessing their values

### Examples

```typescript
// ✅ Good
// File: UserCard.svelte
const userName = 'John Doe';
const MAX_RETRY_ATTEMPTS = 3;

// Store access
$: currentUser = $userStore;

// ❌ Bad
// File: user-card.svelte
const UserName = 'John Doe';
const maxRetryAttempts = 3;
```

## Component Structure

### Single File Components

```svelte
<!-- ✅ Good - organized component structure -->
<script lang="ts">
  // 1. Imports
  import { onMount } from 'svelte';
  import type { User } from '$lib/domain/entities';
  import { userStore } from '$lib/stores';

  // 2. Props
  export let user: User;
  export let onEdit: ((user: User) => void) | undefined = undefined;

  // 3. Local state
  let isEditing = false;

  // 4. Reactive declarations
  $: displayName = user.name.toUpperCase();
  $: canEdit = onEdit !== undefined;

  // 5. Functions
  function handleEdit() {
    isEditing = true;
  }

  function handleSave() {
    onEdit?.(user);
    isEditing = false;
  }

  // 6. Lifecycle
  onMount(() => {
    console.log('Component mounted');
  });
</script>

<!-- 7. Template -->
<div class="user-card">
  <h2>{displayName}</h2>
  <p>{user.email}</p>

  {#if canEdit}
    <button on:click={handleEdit}>Edit</button>
  {/if}
</div>

<!-- 8. Styles -->
<style>
  .user-card {
    padding: 1rem;
    border: 1px solid #ccc;
    border-radius: 4px;
  }

  h2 {
    margin: 0 0 0.5rem;
  }
</style>
```

## Reactivity

### Reactive Declarations

```svelte
<script lang="ts">
  // ✅ Good - reactive declarations
  let count = 0;
  $: doubled = count * 2;
  $: {
    console.log(`Count is ${count}`);
    if (count > 10) {
      console.log('Count is high!');
    }
  }

  // ✅ Good - reactive statements with dependencies
  let firstName = 'John';
  let lastName = 'Doe';
  $: fullName = `${firstName} ${lastName}`;

  // ❌ Bad - not reactive
  let doubled2 = count * 2; // Won't update when count changes
</script>
```

### Stores

```typescript
// ✅ Good - writable store
import { writable } from 'svelte/store';

export const userStore = writable<User | null>(null);

// Usage in components
import { userStore } from '$lib/stores';

$: currentUser = $userStore; // Auto-subscribes and unsubscribes

// ✅ Good - derived store
import { derived } from 'svelte/store';

export const userEmail = derived(
  userStore,
  ($user) => $user?.email ?? 'unknown@example.com'
);

// ✅ Good - custom store
function createTaskStore() {
  const { subscribe, set, update } = writable<Task[]>([]);

  return {
    subscribe,
    addTask: (task: Task) => update((tasks) => [...tasks, task]),
    removeTask: (id: string) => update((tasks) => tasks.filter((t) => t.id !== id)),
    reset: () => set([]),
  };
}

export const taskStore = createTaskStore();
```

## SvelteKit Routing

### Page Components

```svelte
<!-- routes/users/[id]/+page.svelte -->
<script lang="ts">
  import type { PageData } from './$types';

  export let data: PageData;

  $: user = data.user;
</script>

<h1>{user.name}</h1>
<p>{user.email}</p>
```

### Load Functions

```typescript
// routes/users/[id]/+page.ts
import type { PageLoad } from './$types';
import { error } from '@sveltejs/kit';

export const load: PageLoad = async ({ params, fetch }) => {
  const response = await fetch(`/api/users/${params.id}`);

  if (!response.ok) {
    throw error(404, 'User not found');
  }

  const user = await response.json();

  return {
    user,
  };
};
```

### Server Load Functions

```typescript
// routes/users/[id]/+page.server.ts
import type { PageServerLoad } from './$types';
import { error } from '@sveltejs/kit';

export const load: PageServerLoad = async ({ params, locals }) => {
  const user = await locals.userService.findById(params.id);

  if (!user) {
    throw error(404, 'User not found');
  }

  return {
    user,
  };
};
```

### Form Actions

```typescript
// routes/users/+page.server.ts
import type { Actions } from './$types';
import { fail } from '@sveltejs/kit';

export const actions: Actions = {
  create: async ({ request, locals }) => {
    const data = await request.formData();
    const email = data.get('email')?.toString();
    const name = data.get('name')?.toString();

    if (!email || !name) {
      return fail(400, {
        error: 'Email and name are required',
        email,
        name,
      });
    }

    try {
      const user = await locals.userService.createUser({ email, name });
      return { success: true, user };
    } catch (e) {
      return fail(500, {
        error: 'Failed to create user',
        email,
        name,
      });
    }
  },
};
```

### Using Form Actions

```svelte
<!-- routes/users/+page.svelte -->
<script lang="ts">
  import { enhance } from '$app/forms';
  import type { ActionData } from './$types';

  export let form: ActionData;
</script>

<form method="POST" action="?/create" use:enhance>
  <input
    type="email"
    name="email"
    value={form?.email ?? ''}
    required
  />
  <input
    type="text"
    name="name"
    value={form?.name ?? ''}
    required
  />

  {#if form?.error}
    <p class="error">{form.error}</p>
  {/if}

  <button type="submit">Create User</button>
</form>
```

## Offline-First Patterns

### Service Worker

```typescript
// src/service-worker.ts
/// <reference types="@sveltejs/kit" />
import { build, files, version } from '$service-worker';

const CACHE_NAME = `cache-${version}`;
const ASSETS = [...build, ...files];

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches.open(CACHE_NAME).then((cache) => cache.addAll(ASSETS))
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches.keys().then(async (keys) => {
      for (const key of keys) {
        if (key !== CACHE_NAME) await caches.delete(key);
      }
    })
  );
});

self.addEventListener('fetch', (event) => {
  if (event.request.method !== 'GET') return;

  event.respondWith(
    caches.match(event.request).then((cached) => {
      if (cached) return cached;

      return fetch(event.request).then((response) => {
        if (response.ok) {
          const cache = caches.open(CACHE_NAME);
          cache.then((c) => c.put(event.request, response.clone()));
        }
        return response;
      });
    })
  );
});
```

### IndexedDB with Dexie

```typescript
// lib/infrastructure/storage/database.ts
import Dexie, type { Table } from 'dexie';
import type { Task } from '$lib/domain/entities';

export class AppDatabase extends Dexie {
  tasks!: Table<Task, string>;

  constructor() {
    super('AppDatabase');

    this.version(1).stores({
      tasks: 'id, title, status, createdAt',
    });
  }
}

export const db = new AppDatabase();
```

### Sync Engine

```typescript
// lib/infrastructure/sync/sync-engine.ts
import { db } from '../storage/database';
import type { Task } from '$lib/domain/entities';

export class SyncEngine {
  async sync(): Promise<void> {
    // Pull from server
    const response = await fetch('/api/tasks');
    if (response.ok) {
      const serverTasks: Task[] = await response.json();
      await db.tasks.bulkPut(serverTasks);
    }

    // Push local changes
    const pendingTasks = await db.tasks
      .where('syncStatus')
      .equals('pending')
      .toArray();

    for (const task of pendingTasks) {
      try {
        await fetch('/api/tasks', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify(task),
        });

        await db.tasks.update(task.id, { syncStatus: 'synced' });
      } catch (error) {
        console.error('Sync failed for task:', task.id, error);
      }
    }
  }
}
```

## TypeScript Integration

### Type-Safe Props

```svelte
<script lang="ts">
  import type { User } from '$lib/domain/entities';

  // ✅ Good - typed props
  export let user: User;
  export let onEdit: ((user: User) => void) | undefined = undefined;
  export let isLoading = false;

  // ✅ Good - typed event handlers
  function handleClick(event: MouseEvent) {
    console.log('Clicked at', event.clientX, event.clientY);
  }
</script>
```

### Type-Safe Stores

```typescript
// ✅ Good - typed stores
import { writable, type Writable } from 'svelte/store';
import type { User } from '$lib/domain/entities';

export const userStore: Writable<User | null> = writable(null);
```

## Component Patterns

### Slots

```svelte
<!-- Card.svelte -->
<script lang="ts">
  export let title: string;
</script>

<div class="card">
  <header>
    <h2>{title}</h2>
    <slot name="actions" />
  </header>

  <div class="content">
    <slot />
  </div>

  <footer>
    <slot name="footer" />
  </footer>
</div>

<!-- Usage -->
<Card title="User Profile">
  <svelte:fragment slot="actions">
    <button>Edit</button>
  </svelte:fragment>

  <p>User content goes here</p>

  <svelte:fragment slot="footer">
    <button>Save</button>
  </svelte:fragment>
</Card>
```

### Events

```svelte
<!-- Child.svelte -->
<script lang="ts">
  import { createEventDispatcher } from 'svelte';

  const dispatch = createEventDispatcher<{
    save: { id: string; name: string };
    cancel: void;
  }>();

  function handleSave() {
    dispatch('save', { id: '123', name: 'John' });
  }
</script>

<button on:click={handleSave}>Save</button>

<!-- Parent.svelte -->
<script lang="ts">
  function handleSave(event: CustomEvent<{ id: string; name: string }>) {
    console.log('Saved:', event.detail);
  }
</script>

<Child on:save={handleSave} />
```

## Testing

### Vitest Unit Tests

```typescript
// UserCard.test.ts
import { render, screen } from '@testing-library/svelte';
import { describe, it, expect } from 'vitest';
import UserCard from './UserCard.svelte';

describe('UserCard', () => {
  it('should display user name', () => {
    const user = {
      id: '1',
      name: 'John Doe',
      email: 'john@example.com',
    };

    render(UserCard, { props: { user } });

    expect(screen.getByText('John Doe')).toBeInTheDocument();
  });

  it('should call onEdit when edit button clicked', async () => {
    const user = {
      id: '1',
      name: 'John Doe',
      email: 'john@example.com',
    };

    let editCalled = false;
    const onEdit = () => {
      editCalled = true;
    };

    render(UserCard, { props: { user, onEdit } });

    const button = screen.getByText('Edit');
    await button.click();

    expect(editCalled).toBe(true);
  });
});
```

### Playwright E2E Tests

```typescript
// tests/users.spec.ts
import { test, expect } from '@playwright/test';

test('should create new user', async ({ page }) => {
  await page.goto('/users');

  await page.fill('input[name="email"]', 'test@example.com');
  await page.fill('input[name="name"]', 'Test User');
  await page.click('button[type="submit"]');

  await expect(page.locator('text=Test User')).toBeVisible();
});
```

## Styling

### Scoped Styles

```svelte
<style>
  /* ✅ Good - scoped styles */
  .card {
    padding: 1rem;
    border: 1px solid var(--border-color);
  }

  h2 {
    margin: 0;
    font-size: 1.5rem;
  }

  /* ✅ Good - :global for global styles */
  :global(body) {
    font-family: sans-serif;
  }
</style>
```

### CSS Variables

```svelte
<script lang="ts">
  export let color = '#000';
</script>

<div style="--color: {color}">
  <p>Styled text</p>
</div>

<style>
  p {
    color: var(--color);
  }
</style>
```

## Documentation

### JSDoc Comments

```svelte
<script lang="ts">
  /**
   * Represents a user in the system.
   */
  export let user: User;

  /**
   * Callback function called when the user is edited.
   * @param user - The edited user
   */
  export let onEdit: ((user: User) => void) | undefined = undefined;

  /**
   * Handles the edit button click.
   */
  function handleEdit() {
    onEdit?.(user);
  }
</script>
```

## Tooling

### svelte-check

```bash
# Type check Svelte files
svelte-check

# Watch mode
svelte-check --watch
```

### Prettier Configuration

```json
{
  "plugins": ["prettier-plugin-svelte"],
  "overrides": [
    {
      "files": "*.svelte",
      "options": {
        "parser": "svelte"
      }
    }
  ]
}
```

### ESLint Configuration

```json
{
  "extends": [
    "eslint:recommended",
    "plugin:@typescript-eslint/recommended",
    "plugin:svelte/recommended"
  ],
  "parser": "@typescript-eslint/parser",
  "parserOptions": {
    "extraFileExtensions": [".svelte"]
  },
  "overrides": [
    {
      "files": ["*.svelte"],
      "parser": "svelte-eslint-parser",
      "parserOptions": {
        "parser": "@typescript-eslint/parser"
      }
    }
  ]
}
```

## Summary

- Leverage Svelte's reactivity with `$:` declarations
- Use TypeScript for type safety
- Follow SvelteKit conventions for routing and data loading
- Implement offline-first with service workers and IndexedDB
- Write tests with Vitest and Playwright
- Use svelte-check for type checking
- Keep components simple and composable
- Use stores for shared state

