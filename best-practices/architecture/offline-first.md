# Offline-First Architecture Best Practices

## Overview

Offline-first architecture is a design approach where applications function fully (or perform critical operations) without internet connectivity. The local database serves as the single source of truth, with network synchronization happening in the background. This approach delivers superior user experience, performance, and resilience in real-world network conditions.

## Core Principles

### 1. Local Database as Single Source of Truth

**The local database is the canonical source of all application data.**

```
Traditional (Network-First):
UI → Network → Cache

Offline-First:
UI → Local DB → Sync Engine → Network
```

**Benefits**:

- Instant UI responsiveness (no network latency)
- Consistent behavior regardless of connectivity
- Simplified data flow and state management
- Guaranteed functionality offline

### 2. Network as Enhancement, Not Requirement

The network enriches the experience but never blocks core functionality:

- ✅ App works fully offline
- ✅ Data syncs when connectivity returns
- ✅ Users never see loading spinners for local data
- ✅ Optimistic UI updates feel instant

### 3. Eventual Consistency

Accept that local and remote data may temporarily diverge:

- Local changes are applied immediately
- Sync happens asynchronously in background
- Conflicts are resolved with defined strategies
- System converges to consistent state over time

## Architecture Components

### High-Level Architecture

```
┌─────────────────────────────────────────────────┐
│                  UI Layer                        │
│         (React, SwiftUI, Compose, Flutter)      │
└────────────────────┬────────────────────────────┘
                     │ Observes State
┌────────────────────▼────────────────────────────┐
│            Presentation Layer                    │
│         (ViewModels, State Management)          │
└────────────────────┬────────────────────────────┘
                     │ Delegates Operations
┌────────────────────▼────────────────────────────┐
│              Repository Layer                    │
│         (Abstraction Boundary)                  │
└─────┬──────────────────────────────────┬────────┘
      │                                   │
┌─────▼──────────┐              ┌────────▼────────┐
│  Local Data    │              │  Sync Engine    │
│    Source      │◄─────────────┤  (Background)   │
│  (SQLite, etc) │              │                 │
└────────────────┘              └────────┬────────┘
                                         │
                                ┌────────▼────────┐
                                │  Remote API     │
                                │   (Network)     │
                                └─────────────────┘
```

### Component Responsibilities

#### UI Layer

- Displays data from local database
- Captures user input
- Never directly accesses network
- Reacts to local data changes

#### Presentation Layer

- Manages UI state
- Coordinates optimistic updates
- Transforms data for display
- Handles user actions

#### Repository Layer

- Abstracts data sources
- Provides unified API for data access
- Coordinates local and sync operations
- Enforces business rules

#### Local Data Source

- Stores all application data
- Provides reactive queries (Flow, Observable)
- Tracks sync status and metadata
- Maintains data integrity

#### Sync Engine

- Runs in background
- Pushes local changes to server
- Pulls remote updates
- Resolves conflicts
- Handles retry logic

## Local Storage Strategies

### 1. SQLite (Mobile & Desktop)

**Best for**: Structured relational data

**Platforms**: Android (Room), iOS (Core Data, GRDB), Desktop (SQLite)

**Schema Design**:

```sql
CREATE TABLE tasks (
  id TEXT PRIMARY KEY,
  title TEXT NOT NULL,
  completed INTEGER DEFAULT 0,
  
  -- Sync metadata
  synced INTEGER DEFAULT 0,
  last_modified INTEGER NOT NULL,
  version INTEGER DEFAULT 1,
  deleted INTEGER DEFAULT 0
);

CREATE INDEX idx_tasks_synced ON tasks(synced);
CREATE INDEX idx_tasks_modified ON tasks(last_modified);
```

**Key Features**:

- ACID transactions
- Complex queries with SQL
- Mature ecosystem
- Excellent performance

### 2. IndexedDB (Web)

**Best for**: Browser-based applications

**Platforms**: Web (all modern browsers)

**Example with Dexie.js**:

```typescript
import Dexie from 'dexie';

class AppDatabase extends Dexie {
  tasks!: Dexie.Table<Task, string>;
  
  constructor() {
    super('AppDatabase');
    this.version(1).stores({
      tasks: 'id, synced, lastModified, deleted'
    });
  }
}

const db = new AppDatabase();

// Query unsynced items
const unsyncedTasks = await db.tasks
  .where('synced').equals(0)
  .toArray();
```

**Key Features**:

- Asynchronous API
- Indexed queries
- Large storage capacity (50MB+)
- Transaction support

### 3. Protocol Buffers (Cross-Platform)

**Best for**: Shared data models across platforms

**Platforms**: All (language-agnostic)

**Example**:

```protobuf
syntax = "proto3";

message Task {
  string id = 1;
  string title = 2;
  bool completed = 3;
  
  // Sync metadata
  bool synced = 4;
  int64 last_modified = 5;
  int32 version = 6;
}
```

**Key Features**:

- Compact binary format
- Strong typing
- Cross-platform compatibility
- Efficient serialization

### 4. Realm (Mobile)

**Best for**: Object-oriented data models

**Platforms**: iOS, Android, React Native

**Example**:

```swift
class Task: Object {
  @Persisted(primaryKey: true) var id: String
  @Persisted var title: String
  @Persisted var completed: Bool
  
  // Sync metadata
  @Persisted var synced: Bool = false
  @Persisted var lastModified: Date
}

// Reactive query
let tasks = realm.objects(Task.self)
  .observe { changes in
    // UI updates automatically
  }
```

**Key Features**:

- Object-oriented API
- Live queries
- Built-in sync (Realm Sync)
- Cross-platform

## Sync Patterns

### 1. Pull-Based Sync (Server → Client)

**Pattern**: Client periodically fetches updates from server

**When to Use**:

- Read-heavy applications
- Infrequent updates
- Simple conflict scenarios

**Implementation**:

```typescript
async function pullSync() {
  const lastSync = await getLastSyncTimestamp();
  
  // Fetch changes since last sync
  const response = await api.get('/sync/changes', {
    params: { since: lastSync }
  });
  
  // Apply changes to local database
  await db.transaction('rw', db.tasks, async () => {
    for (const change of response.changes) {
      if (change.deleted) {
        await db.tasks.delete(change.id);
      } else {
        await db.tasks.put(change);
      }
    }
  });
  
  // Update sync timestamp
  await setLastSyncTimestamp(response.timestamp);
}
```

**Strategies**:

- **Polling**: Check for updates at fixed intervals
- **Long-Polling**: Keep connection open until updates available
- **Webhooks**: Server notifies client of changes (requires persistent connection)

### 2. Push-Based Sync (Client → Server)

**Pattern**: Client sends local changes to server

**When to Use**:

- Write-heavy applications
- Real-time collaboration
- Critical data must reach server quickly

**Implementation**:

```typescript
async function pushSync() {
  // Get unsynced local changes
  const unsyncedTasks = await db.tasks
    .where('synced').equals(0)
    .toArray();
  
  if (unsyncedTasks.length === 0) return;
  
  try {
    // Send changes to server
    const response = await api.post('/sync/push', {
      changes: unsyncedTasks
    });
    
    // Mark as synced
    await db.transaction('rw', db.tasks, async () => {
      for (const task of unsyncedTasks) {
        await db.tasks.update(task.id, { synced: 1 });
      }
    });
  } catch (error) {
    // Retry later
    scheduleRetry();
  }
}
```

**Strategies**:

- **Immediate**: Push on every change
- **Batched**: Accumulate changes and push periodically
- **Opportunistic**: Push when network conditions are optimal

### 3. Bidirectional Sync

**Pattern**: Combine pull and push for full synchronization

**When to Use**:

- Multi-device applications
- Collaborative features
- Complex data models

**Implementation**:

```typescript
async function bidirectionalSync() {
  // 1. Push local changes first
  await pushSync();
  
  // 2. Pull remote changes
  await pullSync();
  
  // 3. Resolve any conflicts
  await resolveConflicts();
}
```

### 4. Delta Sync (Incremental)

**Pattern**: Only sync changes since last sync

**Benefits**:

- Reduced bandwidth
- Faster sync times
- Lower battery consumption

**Implementation**:

```typescript
interface SyncDelta {
  since: number;
  changes: Change[];
  deletions: string[];
  timestamp: number;
}

async function deltaSync() {
  const lastSync = await getLastSyncTimestamp();
  
  // Server returns only changes since lastSync
  const delta: SyncDelta = await api.get('/sync/delta', {
    params: { since: lastSync }
  });
  
  await applyDelta(delta);
  await setLastSyncTimestamp(delta.timestamp);
}
```

## Conflict Resolution Strategies

### 1. Last Write Wins (LWW)

**Strategy**: Most recent change takes precedence

**When to Use**:

- Simple data models
- Single-user scenarios
- Non-critical data

**Implementation**:

```typescript
function resolveConflict(local: Task, remote: Task): Task {
  return local.lastModified > remote.lastModified 
    ? local 
    : remote;
}
```

**Pros**:

- Simple to implement
- No user intervention needed
- Predictable behavior

**Cons**:

- Data loss possible
- Not suitable for collaborative editing

### 2. First Write Wins (FWW)

**Strategy**: First change is preserved, later changes rejected

**When to Use**:

- Reservation systems
- Inventory management
- Resource allocation

**Implementation**:

```typescript
function resolveConflict(local: Task, remote: Task): Task {
  return local.version < remote.version 
    ? local 
    : remote;
}
```

### 3. Custom Merge Logic

**Strategy**: Application-specific rules for merging changes

**When to Use**:

- Complex business rules
- Field-level merging needed
- Collaborative editing

**Implementation**:

```typescript
function mergeTask(local: Task, remote: Task): Task {
  return {
    id: local.id,
    // Merge individual fields
    title: remote.title, // Server wins for title
    completed: local.completed || remote.completed, // OR logic
    tags: [...new Set([...local.tags, ...remote.tags])], // Union
    lastModified: Math.max(local.lastModified, remote.lastModified)
  };
}
```

### 4. CRDTs (Conflict-free Replicated Data Types)

**Strategy**: Mathematical structures that guarantee convergence

**When to Use**:

- Real-time collaboration
- Distributed systems
- Complex conflict scenarios

**Types**:

- **G-Counter**: Grow-only counter
- **PN-Counter**: Positive-negative counter
- **LWW-Element-Set**: Last-write-wins set
- **OR-Set**: Observed-remove set

**Example (Simplified)**:

```typescript
class LWWRegister<T> {
  constructor(
    private value: T,
    private timestamp: number,
    private nodeId: string
  ) {}
  
  merge(other: LWWRegister<T>): LWWRegister<T> {
    if (this.timestamp > other.timestamp) {
      return this;
    } else if (this.timestamp < other.timestamp) {
      return other;
    } else {
      // Tie-break with node ID
      return this.nodeId > other.nodeId ? this : other;
    }
  }
}
```

### 5. Operational Transformation (OT)

**Strategy**: Transform operations to maintain consistency

**When to Use**:

- Text editing
- Real-time collaboration
- Order-dependent operations

**Example**:

```typescript
function transform(op1: Operation, op2: Operation): Operation {
  // Transform op1 against op2
  if (op1.type === 'insert' && op2.type === 'insert') {
    if (op1.position < op2.position) {
      return op1;
    } else {
      return { ...op1, position: op1.position + op2.length };
    }
  }
  // ... more transformation rules
}
```

### 6. User-Driven Resolution

**Strategy**: Present conflicts to user for manual resolution

**When to Use**:

- Critical data
- Complex conflicts
- User context needed

**Implementation**:

```typescript
async function resolveConflict(
  local: Task, 
  remote: Task
): Promise<Task> {
  // Show conflict UI
  const resolution = await showConflictDialog({
    local,
    remote,
    options: ['Keep Local', 'Keep Remote', 'Merge']
  });
  
  switch (resolution.choice) {
    case 'Keep Local':
      return local;
    case 'Keep Remote':
      return remote;
    case 'Merge':
      return resolution.mergedValue;
  }
}
```

## Queue Management

### Operation Queue Pattern

**Purpose**: Track pending operations for reliable sync

**Schema**:

```sql
CREATE TABLE sync_queue (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  operation_type TEXT NOT NULL, -- 'INSERT', 'UPDATE', 'DELETE'
  entity_type TEXT NOT NULL,    -- 'task', 'note', etc.
  entity_id TEXT NOT NULL,
  payload TEXT,                 -- JSON data
  created_at INTEGER NOT NULL,
  retry_count INTEGER DEFAULT 0,
  last_error TEXT
);

CREATE INDEX idx_queue_created ON sync_queue(created_at);
```

**Implementation**:

```typescript
class SyncQueue {
  async enqueue(operation: SyncOperation) {
    await db.syncQueue.add({
      operationType: operation.type,
      entityType: operation.entityType,
      entityId: operation.entityId,
      payload: JSON.stringify(operation.data),
      createdAt: Date.now(),
      retryCount: 0
    });
  }
  
  async processQueue() {
    const operations = await db.syncQueue
      .orderBy('createdAt')
      .toArray();
    
    for (const op of operations) {
      try {
        await this.executeOperation(op);
        await db.syncQueue.delete(op.id);
      } catch (error) {
        await this.handleFailure(op, error);
      }
    }
  }
  
  private async handleFailure(op: QueuedOperation, error: Error) {
    const maxRetries = 5;
    
    if (op.retryCount >= maxRetries) {
      // Move to dead letter queue or alert user
      await this.moveToDeadLetterQueue(op);
    } else {
      // Increment retry count and schedule retry
      await db.syncQueue.update(op.id, {
        retryCount: op.retryCount + 1,
        lastError: error.message
      });
    }
  }
}
```

### Deduplication

**Problem**: Same operation queued multiple times

**Solution**: Use idempotency keys

```typescript
interface SyncOperation {
  idempotencyKey: string; // UUID generated on creation
  type: 'INSERT' | 'UPDATE' | 'DELETE';
  entityId: string;
  data: any;
}

async function enqueue(operation: SyncOperation) {
  // Check if operation already exists
  const existing = await db.syncQueue
    .where('idempotencyKey')
    .equals(operation.idempotencyKey)
    .first();
  
  if (!existing) {
    await db.syncQueue.add(operation);
  }
}
```

## Network State Detection

### Connectivity Monitoring

**Web**:

```typescript
// Listen for online/offline events
window.addEventListener('online', () => {
  console.log('Network restored');
  triggerSync();
});

window.addEventListener('offline', () => {
  console.log('Network lost');
  pauseSync();
});

// Check current status
const isOnline = navigator.onLine;
```

**React Native**:

```typescript
import NetInfo from '@react-native-community/netinfo';

// Subscribe to network state
const unsubscribe = NetInfo.addEventListener(state => {
  console.log('Connection type:', state.type);
  console.log('Is connected?', state.isConnected);
  
  if (state.isConnected) {
    triggerSync();
  }
});
```

**Flutter**:

```dart
import 'package:connectivity_plus/connectivity_plus.dart';

final connectivity = Connectivity();

// Listen to connectivity changes
connectivity.onConnectivityChanged.listen((result) {
  if (result != ConnectivityResult.none) {
    triggerSync();
  }
});
```

### Network Quality Detection

**Beyond binary online/offline**:

```typescript
interface NetworkQuality {
  type: 'wifi' | '4g' | '3g' | '2g' | 'none';
  effectiveType: 'slow-2g' | '2g' | '3g' | '4g';
  downlink: number; // Mbps
  rtt: number; // Round-trip time in ms
}

function getNetworkQuality(): NetworkQuality {
  const connection = (navigator as any).connection;
  
  return {
    type: connection.type,
    effectiveType: connection.effectiveType,
    downlink: connection.downlink,
    rtt: connection.rtt
  };
}

// Adjust sync strategy based on quality
function shouldSync(quality: NetworkQuality): boolean {
  // Only sync on WiFi or good cellular
  return quality.type === 'wifi' || 
         quality.effectiveType === '4g';
}
```

## Cross-Platform Examples

### SvelteKit + IndexedDB

```typescript
// stores/tasks.ts
import { writable } from 'svelte/store';
import { db } from '$lib/db';

function createTaskStore() {
  const { subscribe, set } = writable<Task[]>([]);
  
  // Load from IndexedDB
  db.tasks.toArray().then(set);
  
  // Watch for changes
  db.tasks.hook('creating', () => {
    db.tasks.toArray().then(set);
  });
  
  return {
    subscribe,
    add: async (task: Task) => {
      await db.tasks.add({ ...task, synced: false });
      syncEngine.triggerSync();
    }
  };
}

export const tasks = createTaskStore();
```

### Flutter + Drift (SQLite)

```dart
// database.dart
@DriftDatabase(tables: [Tasks])
class AppDatabase extends _$AppDatabase {
  AppDatabase() : super(_openConnection());
  
  @override
  int get schemaVersion => 1;
  
  // Reactive query
  Stream<List<Task>> watchAllTasks() {
    return select(tasks).watch();
  }
  
  // Insert with sync flag
  Future<int> insertTask(TasksCompanion task) {
    return into(tasks).insert(
      task.copyWith(synced: Value(false))
    );
  }
}

// UI
class TaskList extends StatelessWidget {
  @override
  Widget build(BuildContext context) {
    final database = Provider.of<AppDatabase>(context);
    
    return StreamBuilder<List<Task>>(
      stream: database.watchAllTasks(),
      builder: (context, snapshot) {
        final tasks = snapshot.data ?? [];
        return ListView.builder(
          itemCount: tasks.length,
          itemBuilder: (context, index) {
            return TaskTile(task: tasks[index]);
          },
        );
      },
    );
  }
}
```

### React Native + WatermelonDB

```typescript
// models/Task.ts
import { Model } from '@nozbe/watermelondb';
import { field, date } from '@nozbe/watermelondb/decorators';

export class Task extends Model {
  static table = 'tasks';
  
  @field('title') title!: string;
  @field('completed') completed!: boolean;
  @field('synced') synced!: boolean;
  @date('last_modified') lastModified!: Date;
}

// Component
import { useDatabase } from '@nozbe/watermelondb/hooks';
import { Q } from '@nozbe/watermelondb';

function TaskList() {
  const database = useDatabase();
  const tasks = useObservable(
    database.collections.get('tasks').query().observe()
  );
  
  const addTask = async (title: string) => {
    await database.write(async () => {
      await database.collections.get('tasks').create(task => {
        task.title = title;
        task.completed = false;
        task.synced = false;
        task.lastModified = new Date();
      });
    });
  };
  
  return (
    <FlatList
      data={tasks}
      renderItem={({ item }) => <TaskItem task={item} />}
    />
  );
}
```

## Best Practices

### 1. Design for Offline from Day One

Don't retrofit offline support later. Build with local-first architecture from the start.

### 2. Use Reactive Data Flows

Leverage reactive patterns (Flow, Observable, Stream) so UI automatically updates when data changes.

### 3. Implement Optimistic UI

Apply changes locally immediately, then sync in background. Roll back only if sync fails.

### 4. Track Sync Metadata

Every entity should have:

- `synced` flag
- `lastModified` timestamp
- `version` number
- `deleted` flag (for soft deletes)

### 5. Handle Conflicts Gracefully

Choose appropriate conflict resolution strategy for your use case. Don't lose user data.

### 6. Batch Operations

Group multiple changes into single sync request to reduce network overhead.

### 7. Implement Retry Logic

Use exponential backoff for failed sync attempts. Don't hammer the server.

### 8. Monitor Sync Health

Track sync success rate, latency, and queue depth. Alert on anomalies.

### 9. Test Offline Scenarios

Simulate poor network conditions in tests. Use tools like Network Link Conditioner.

### 10. Provide Sync Status UI

Show users when data is syncing, synced, or has conflicts. Build trust through transparency.

## Common Pitfalls

### 1. Treating Network as Reliable

❌ **Wrong**: Assume network is always available
✅ **Correct**: Design for intermittent connectivity

### 2. Blocking UI on Network

❌ **Wrong**: Show spinner while waiting for API
✅ **Correct**: Show local data immediately, sync in background

### 3. Ignoring Conflicts

❌ **Wrong**: Overwrite without checking for conflicts
✅ **Correct**: Detect and resolve conflicts appropriately

### 4. No Sync Metadata

❌ **Wrong**: Store only business data
✅ **Correct**: Include sync flags, timestamps, versions

### 5. Synchronous Sync

❌ **Wrong**: Block user actions during sync
✅ **Correct**: Sync asynchronously in background

### 6. Poor Error Handling

❌ **Wrong**: Fail silently or crash on sync errors
✅ **Correct**: Retry with backoff, log errors, notify user

### 7. Unbounded Queue Growth

❌ **Wrong**: Let sync queue grow indefinitely
✅ **Correct**: Implement queue limits and dead letter handling

## Rust Offline-First Patterns

Rust's type system and async capabilities make it excellent for offline-first applications. SQLite provides robust local storage with strong ACID guarantees.

### Local Storage with SQLite

```rust
use sqlx::sqlite::SqlitePool;

// Define schema
pub struct Task {
    pub id: String,
    pub title: String,
    pub completed: bool,
    pub synced: bool,
    pub last_modified: i64,
}

// Repository with sync metadata
pub struct TaskRepository {
    pool: SqlitePool,
}

impl TaskRepository {
    pub async fn create(&self, task: &Task) -> Result<(), Error> {
        sqlx::query(
            "INSERT INTO tasks (id, title, completed, synced, last_modified) 
             VALUES (?, ?, ?, ?, ?)"
        )
        .bind(&task.id)
        .bind(&task.title)
        .bind(task.completed)
        .bind(false) // Not synced initially
        .bind(chrono::Utc::now().timestamp())
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
    
    pub async fn get_unsynced(&self) -> Result<Vec<Task>, Error> {
        sqlx::query_as::<_, Task>(
            "SELECT * FROM tasks WHERE synced = false"
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Into::into)
    }
}
```

### Sync Engine with Tokio

```rust
use tokio::time::{interval, Duration};

pub struct SyncEngine {
    repository: Arc<TaskRepository>,
    api_client: Arc<ApiClient>,
}

impl SyncEngine {
    pub async fn start_background_sync(self: Arc<Self>) {
        let mut ticker = interval(Duration::from_secs(30));
        
        loop {
            ticker.tick().await;
            
            if let Err(e) = self.sync().await {
                eprintln!("Sync error: {}", e);
                // Retry on next interval
            }
        }
    }
    
    pub async fn sync(&self) -> Result<(), Error> {
        // Push local changes
        self.push_changes().await?;
        
        // Pull remote changes
        self.pull_changes().await?;
        
        Ok(())
    }
    
    async fn push_changes(&self) -> Result<(), Error> {
        let unsynced = self.repository.get_unsynced().await?;
        
        for task in unsynced {
            self.api_client.push_task(&task).await?;
            self.repository.mark_synced(&task.id).await?;
        }
        
        Ok(())
    }
    
    async fn pull_changes(&self) -> Result<(), Error> {
        let remote_tasks = self.api_client.fetch_changes().await?;
        
        for remote_task in remote_tasks {
            let local = self.repository.get(&remote_task.id).await?;
            
            let resolved = match local {
                Some(local_task) => self.resolve_conflict(&local_task, &remote_task)?,
                None => remote_task,
            };
            
            self.repository.upsert(&resolved).await?;
        }
        
        Ok(())
    }
    
    fn resolve_conflict(&self, local: &Task, remote: &Task) -> Result<Task, Error> {
        // Last-write-wins strategy
        if remote.last_modified > local.last_modified {
            Ok(remote.clone())
        } else {
            Ok(local.clone())
        }
    }
}
```

### Operation Queue

```rust
pub struct OperationQueue {
    pool: SqlitePool,
}

#[derive(Debug, Clone)]
pub struct QueuedOperation {
    pub id: i64,
    pub operation_type: String,
    pub entity_id: String,
    pub payload: String,
    pub retry_count: i32,
}

impl OperationQueue {
    pub async fn enqueue(&self, op: &QueuedOperation) -> Result<(), Error> {
        sqlx::query(
            "INSERT INTO sync_queue (operation_type, entity_id, payload, retry_count) 
             VALUES (?, ?, ?, ?)"
        )
        .bind(&op.operation_type)
        .bind(&op.entity_id)
        .bind(&op.payload)
        .bind(0)
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
    
    pub async fn process_all(&self, max_retries: i32) -> Result<(), Error> {
        loop {
            let ops = sqlx::query_as::<_, QueuedOperation>(
                "SELECT * FROM sync_queue ORDER BY id LIMIT 10"
            )
            .fetch_all(&self.pool)
            .await?;
            
            if ops.is_empty() {
                break;
            }
            
            for op in ops {
                match self.process_operation(&op).await {
                    Ok(()) => {
                        sqlx::query("DELETE FROM sync_queue WHERE id = ?")
                            .bind(op.id)
                            .execute(&self.pool)
                            .await?;
                    }
                    Err(_) if op.retry_count < max_retries => {
                        sqlx::query("UPDATE sync_queue SET retry_count = ? WHERE id = ?")
                            .bind(op.retry_count + 1)
                            .bind(op.id)
                            .execute(&self.pool)
                            .await?;
                    }
                    Err(_) => {
                        // Move to dead letter queue
                        sqlx::query("UPDATE sync_queue SET status = 'failed' WHERE id = ?")
                            .bind(op.id)
                            .execute(&self.pool)
                            .await?;
                    }
                }
            }
        }
        
        Ok(())
    }
    
    async fn process_operation(&self, op: &QueuedOperation) -> Result<(), Error> {
        // Process based on operation type
        match op.operation_type.as_str() {
            "create" => self.process_create(op).await,
            "update" => self.process_update(op).await,
            "delete" => self.process_delete(op).await,
            _ => Err(Error::UnknownOperation),
        }
    }
}
```

For comprehensive Rust offline-first patterns, see [best-practices/architecture/offline-first.md](../../best-practices/architecture/offline-first.md) and [best-practices/rust/](../../best-practices/rust/).

## Summary

Offline-first architecture treats the local database as the single source of truth, with network synchronization happening asynchronously in the background. This approach delivers superior performance, reliability, and user experience across all network conditions.

**Key Principles**:

- Local database is the source of truth
- Network enhances but never blocks
- Eventual consistency is acceptable
- Conflicts are resolved systematically
- Sync happens in background

**Essential Components**:

- Local storage (SQLite, IndexedDB, Realm)
- Sync engine (background tasks)
- Operation queue (reliable delivery)
- Conflict resolution (data integrity)
- Network monitoring (adaptive sync)

By following these patterns and practices, you can build applications that feel fast, reliable, and trustworthy—even in the most challenging network environments.
