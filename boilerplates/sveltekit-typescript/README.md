# SvelteKit TypeScript Offline-First Boilerplate

A production-ready SvelteKit boilerplate with offline-first architecture, hexagonal design, and IndexedDB storage using Dexie.js.

## Features

- ✅ **Offline-First Architecture**: Works seamlessly without internet connection
- ✅ **Hexagonal Architecture**: Clean separation of concerns with domain, application, infrastructure, and presentation layers
- ✅ **IndexedDB Storage**: Local data persistence using Dexie.js
- ✅ **Sync Engine**: Automatic synchronization when online with queue management
- ✅ **Network Detection**: Real-time online/offline status monitoring
- ✅ **Service Worker**: PWA support with offline caching
- ✅ **TypeScript**: Full type safety throughout the application
- ✅ **Svelte 5**: Latest Svelte with runes and modern patterns
- ✅ **Vitest**: Fast unit testing setup
- ✅ **ESLint + Prettier**: Code quality and formatting

## Architecture

```
src/
├── domain/                      # Core business logic
│   ├── entities/               # Business entities with validation
│   ├── value-objects/          # Immutable value objects
│   └── repositories/           # Repository interfaces (ports)
├── application/                # Use cases and orchestration
│   ├── use-cases/             # Business use cases
│   └── state/                 # Svelte stores for state management
├── infrastructure/             # External concerns
│   ├── storage/               # IndexedDB with Dexie.js
│   ├── repositories/          # Repository implementations
│   └── sync/                  # Sync engine and network monitoring
├── presentation/               # UI layer
│   ├── components/            # Svelte components
│   └── styles/                # Global styles
└── routes/                     # SvelteKit routes
```

## Getting Started

### Prerequisites

- Node.js 18+ and npm/pnpm/yarn

### Installation

```bash
# Install dependencies
npm install

# Start development server
npm run dev

# Build for production
npm run build

# Preview production build
npm run preview
```

### Running Tests

```bash
# Run tests once
npm test

# Run tests in watch mode
npm run test:watch
```

### Code Quality

```bash
# Type checking
npm run check

# Linting
npm run lint

# Formatting
npm run format
```

## Usage

### Creating a New Entity

1. Define the entity in `src/domain/entities/`
2. Create value objects in `src/domain/value-objects/`
3. Define repository interface in `src/domain/repositories/`
4. Implement repository in `src/infrastructure/repositories/`
5. Create use cases in `src/application/use-cases/`
6. Add to state management in `src/application/state/`

### Example: Task Entity

```typescript
// Domain entity with business logic
export class Task {
  constructor(
    public readonly id: TaskId,
    public title: string,
    public status: TaskStatus,
    public readonly createdAt: Date,
    public updatedAt: Date
  ) {
    this.validate();
  }

  complete(): void {
    this.status = 'completed';
    this.updatedAt = new Date();
  }
}
```

### Offline-First Workflow

1. **User Action**: User creates/updates/deletes data
2. **Local Storage**: Data saved immediately to IndexedDB
3. **Sync Queue**: Operation queued for synchronization
4. **Network Detection**: Monitor online/offline status
5. **Auto Sync**: Automatically sync when connection restored
6. **Conflict Resolution**: Handle conflicts with server data

### Sync Engine

The sync engine automatically handles:

- Queuing operations when offline
- Retrying failed syncs (up to 3 attempts)
- Network state monitoring
- Background synchronization

```typescript
// Queue an operation
await syncEngine.queueOperation('create', 'task', taskId, taskData);

// Manual sync trigger
await syncEngine.sync();

// Get pending sync count
const count = await syncEngine.getPendingCount();
```

### IndexedDB with Dexie.js

```typescript
// Define database schema
export class AppDatabase extends Dexie {
  tasks!: EntityTable<TaskData, 'id'>;
  syncQueue!: EntityTable<SyncQueueItem, 'id'>;

  constructor() {
    super('OfflineFirstApp');
    this.version(1).stores({
      tasks: 'id, status, createdAt, updatedAt',
      syncQueue: '++id, timestamp, entityType'
    });
  }
}

// Use the database
await db.tasks.add(taskData);
const tasks = await db.tasks.toArray();
```

### Service Worker

The service worker provides:

- Static asset caching
- Network-first with cache fallback
- Automatic cache versioning
- Offline page support

## Project Structure Details

### Domain Layer

Contains pure business logic with no external dependencies:

- **Entities**: Objects with identity and lifecycle
- **Value Objects**: Immutable objects defined by their attributes
- **Repository Interfaces**: Contracts for data access (ports)

### Application Layer

Orchestrates business logic and manages application state:

- **Use Cases**: Single-purpose business operations
- **State Management**: Svelte stores for reactive state

### Infrastructure Layer

Implements technical concerns:

- **Storage**: IndexedDB implementation with Dexie.js
- **Repositories**: Concrete implementations of repository interfaces
- **Sync Engine**: Handles offline operations and synchronization
- **Network Monitor**: Detects online/offline status

### Presentation Layer

UI components and styling:

- **Components**: Reusable Svelte components
- **Routes**: SvelteKit pages and layouts
- **Styles**: Global CSS and component styles

## Configuration

### Database Schema

Modify `src/infrastructure/storage/Database.ts` to add new tables:

```typescript
this.version(2).stores({
  tasks: 'id, status, createdAt',
  users: 'id, email, name', // New table
  syncQueue: '++id, timestamp'
});
```

### Service Worker

Customize caching strategy in `src/service-worker.ts`:

```typescript
// Add custom caching logic
if (url.pathname.startsWith('/api/')) {
  // Network-only for API calls
  return fetch(event.request);
}
```

## Deployment

### Static Hosting

The app builds to a static site suitable for:

- Netlify
- Vercel
- GitHub Pages
- Any static hosting service

```bash
npm run build
# Deploy the 'build' directory
```

### PWA Installation

Users can install the app on their devices:

1. Visit the site in a supported browser
2. Click "Install" or "Add to Home Screen"
3. App works offline after installation

## Best Practices

### Domain Logic

- Keep business logic in domain entities
- Use value objects for immutable data
- Define clear repository interfaces

### State Management

- Use Svelte stores for reactive state
- Keep stores focused and single-purpose
- Derive computed values with `derived` stores

### Offline-First

- Always save to local storage first
- Queue operations for sync
- Handle network state changes
- Provide clear sync status to users

### Testing

- Test domain logic thoroughly
- Mock repository implementations
- Test use cases in isolation
- Test component behavior

## Troubleshooting

### IndexedDB Issues

- Check browser console for errors
- Clear IndexedDB in DevTools → Application → Storage
- Verify database schema version

### Service Worker Issues

- Unregister old service workers in DevTools
- Clear cache in DevTools → Application → Cache Storage
- Check service worker status in DevTools → Application → Service Workers

### Sync Issues

- Check network status indicator
- Verify sync queue in IndexedDB
- Check browser console for sync errors

## Resources

- [SvelteKit Documentation](https://kit.svelte.dev/)
- [Dexie.js Documentation](https://dexie.org/)
- [Service Workers MDN](https://developer.mozilla.org/en-US/docs/Web/API/Service_Worker_API)
- [Offline-First Patterns](https://developer.android.com/topic/architecture/data-layer/offline-first)

## License

MIT
