# Offline-First Architecture Guide

**Purpose**: Comprehensive guidance for building applications that work seamlessly offline and online.

**Applies To**: Mobile applications, web applications, and any system requiring offline functionality.

---

## Core Principles

### 1. Local-First Data
- All data stored locally first
- Sync to server when possible
- No blocking on network
- Graceful degradation

### 2. Optimistic Updates
- Update UI immediately
- Sync in background
- Handle conflicts gracefully
- Maintain consistency

### 3. Conflict Resolution
- Last-write-wins (simple)
- Custom merge logic (complex)
- User intervention (conflicts)
- Operational transformation (collaborative)

### 4. Eventual Consistency
- Accept temporary inconsistency
- Resolve conflicts asynchronously
- Monitor for gaps
- Rebuild when needed

---

## Architecture Patterns

### Local Storage Strategy

**SQLite (Mobile)**:
```swift
// iOS with SQLite
import SQLite

let db = try Connection("path/to/db.sqlite3")

let users = Table("users")
let id = Expression<Int64>("id")
let name = Expression<String>("name")
let synced = Expression<Bool>("synced")

try db.run(users.create(ifNotExists: true) { t in
    t.column(id, primaryKey: true)
    t.column(name)
    t.column(synced, defaultValue: false)
})
```

**IndexedDB (Web)**:
```javascript
// Web with IndexedDB
const dbRequest = indexedDB.open('myapp', 1);

dbRequest.onupgradeneeded = (event) => {
  const db = event.target.result;
  const store = db.createObjectStore('users', { keyPath: 'id' });
  store.createIndex('synced', 'synced', { unique: false });
};

// Store data
const transaction = db.transaction(['users'], 'readwrite');
const store = transaction.objectStore('users');
store.add({ id: 1, name: 'John', synced: false });
```

**Realm (Mobile)**:
```kotlin
// Kotlin with Realm
import io.realm.kotlin.Realm
import io.realm.kotlin.ext.query

class User : RealmObject {
    @PrimaryKey
    var id: ObjectId = ObjectId()
    var name: String = ""
    var synced: Boolean = false
}

val realm = Realm.open()
realm.write {
    copyToRealm(User().apply {
        name = "John"
        synced = false
    })
}
```

### Sync Strategy

**Command Queue Pattern**:
```typescript
interface Command {
  id: string;
  type: string;
  timestamp: number;
  data: any;
  synced: boolean;
  retries: number;
}

class CommandQueue {
  private queue: Command[] = [];
  private syncing = false;

  async enqueue(command: Command): Promise<void> {
    command.synced = false;
    command.retries = 0;
    this.queue.push(command);
    
    // Update UI immediately
    await this.applyCommand(command);
    
    // Sync in background
    this.syncWhenOnline();
  }

  async syncWhenOnline(): Promise<void> {
    if (this.syncing || !navigator.onLine) return;
    
    this.syncing = true;
    try {
      while (this.queue.length > 0) {
        const command = this.queue[0];
        
        try {
          await this.sendToServer(command);
          command.synced = true;
          this.queue.shift();
        } catch (error) {
          command.retries++;
          
          if (command.retries > 3) {
            // Move to dead letter queue
            this.queue.shift();
            await this.handleFailedCommand(command);
          } else {
            // Exponential backoff
            await this.delay(Math.pow(2, command.retries) * 1000);
          }
        }
      }
    } finally {
      this.syncing = false;
    }
  }

  private async applyCommand(command: Command): Promise<void> {
    switch (command.type) {
      case 'CREATE_USER':
        await this.createUserLocally(command.data);
        break;
      case 'UPDATE_USER':
        await this.updateUserLocally(command.data);
        break;
    }
  }
}
```

### Conflict Resolution

**Last-Write-Wins**:
```typescript
interface SyncedEntity {
  id: string;
  data: any;
  version: number;
  lastModified: number;
  lastModifiedBy: string;
}

class ConflictResolver {
  resolve(local: SyncedEntity, remote: SyncedEntity): SyncedEntity {
    // Simple: last write wins
    if (local.lastModified > remote.lastModified) {
      return local;
    }
    return remote;
  }
}
```

**Custom Merge Logic**:
```typescript
class UserConflictResolver {
  resolve(local: User, remote: User): User {
    return {
      id: local.id,
      name: remote.name, // Server name is authoritative
      email: local.email, // Local email is authoritative
      phone: local.lastModified > remote.lastModified 
        ? local.phone 
        : remote.phone,
      version: Math.max(local.version, remote.version) + 1,
      lastModified: Date.now(),
      lastModifiedBy: 'local'
    };
  }
}
```

**Operational Transformation**:
```typescript
interface Operation {
  type: 'insert' | 'delete' | 'update';
  path: string;
  value?: any;
  timestamp: number;
}

class OT {
  transform(op1: Operation, op2: Operation): Operation {
    // Transform op1 against op2
    if (op1.path === op2.path) {
      if (op1.timestamp < op2.timestamp) {
        // op1 happened first, adjust op2
        return this.adjustOperation(op1, op2);
      }
    }
    return op1;
  }

  private adjustOperation(first: Operation, second: Operation): Operation {
    // Complex transformation logic
    // Depends on operation types and paths
    return second;
  }
}
```

---

## Sync Patterns

### Pull-Based Sync
```typescript
class PullSync {
  async sync(): Promise<void> {
    // Get last sync timestamp
    const lastSync = await this.getLastSyncTime();
    
    // Fetch changes from server
    const changes = await this.fetchChanges(lastSync);
    
    // Apply changes locally
    for (const change of changes) {
      await this.applyChange(change);
    }
    
    // Update sync timestamp
    await this.setLastSyncTime(Date.now());
  }

  private async fetchChanges(since: number): Promise<Change[]> {
    const response = await fetch(`/api/changes?since=${since}`);
    return response.json();
  }

  private async applyChange(change: Change): Promise<void> {
    const local = await this.getLocal(change.id);
    
    if (!local) {
      // New entity
      await this.createLocal(change);
    } else if (change.deleted) {
      // Deleted entity
      await this.deleteLocal(change.id);
    } else {
      // Updated entity
      const resolved = this.resolveConflict(local, change);
      await this.updateLocal(resolved);
    }
  }
}
```

### Push-Based Sync
```typescript
class PushSync {
  async sync(): Promise<void> {
    // Get unsynced changes
    const changes = await this.getUnsyncedChanges();
    
    // Send to server
    const result = await this.sendChanges(changes);
    
    // Mark as synced
    for (const change of result.synced) {
      await this.markSynced(change.id);
    }
    
    // Handle conflicts
    for (const conflict of result.conflicts) {
      await this.handleConflict(conflict);
    }
  }

  private async sendChanges(changes: Change[]): Promise<SyncResult> {
    const response = await fetch('/api/sync', {
      method: 'POST',
      body: JSON.stringify({ changes })
    });
    return response.json();
  }
}
```

### Bidirectional Sync
```typescript
class BidirectionalSync {
  async sync(): Promise<void> {
    // Push local changes
    await this.push();
    
    // Pull remote changes
    await this.pull();
    
    // Resolve any conflicts
    await this.resolveConflicts();
  }

  private async push(): Promise<void> {
    const changes = await this.getUnsyncedChanges();
    const result = await this.sendChanges(changes);
    
    for (const change of result.synced) {
      await this.markSynced(change.id);
    }
  }

  private async pull(): Promise<void> {
    const lastSync = await this.getLastSyncTime();
    const changes = await this.fetchChanges(lastSync);
    
    for (const change of changes) {
      await this.applyChange(change);
    }
  }

  private async resolveConflicts(): Promise<void> {
    const conflicts = await this.getConflicts();
    
    for (const conflict of conflicts) {
      const resolved = this.resolveConflict(conflict.local, conflict.remote);
      await this.updateLocal(resolved);
      await this.markSynced(resolved.id);
    }
  }
}
```

---

## Network Detection and Handling

### Connection State Management
```typescript
class ConnectionManager {
  private isOnline = navigator.onLine;
  private listeners: ((online: boolean) => void)[] = [];

  constructor() {
    window.addEventListener('online', () => this.setOnline(true));
    window.addEventListener('offline', () => this.setOnline(false));
  }

  private setOnline(online: boolean): void {
    if (this.isOnline !== online) {
      this.isOnline = online;
      this.notifyListeners();
      
      if (online) {
        this.onOnline();
      } else {
        this.onOffline();
      }
    }
  }

  private async onOnline(): Promise<void> {
    // Sync queued commands
    await this.syncQueue.syncWhenOnline();
    
    // Pull remote changes
    await this.pullSync.sync();
  }

  private onOffline(): void {
    // Show offline indicator
    this.ui.showOfflineIndicator();
  }

  subscribe(listener: (online: boolean) => void): void {
    this.listeners.push(listener);
  }

  private notifyListeners(): void {
    this.listeners.forEach(listener => listener(this.isOnline));
  }
}
```

### Retry Logic
```typescript
class RetryStrategy {
  async executeWithRetry<T>(
    fn: () => Promise<T>,
    maxRetries: number = 3,
    backoffMs: number = 1000
  ): Promise<T> {
    let lastError: Error | null = null;
    
    for (let attempt = 0; attempt < maxRetries; attempt++) {
      try {
        return await fn();
      } catch (error) {
        lastError = error as Error;
        
        if (attempt < maxRetries - 1) {
          const delay = backoffMs * Math.pow(2, attempt);
          await this.sleep(delay);
        }
      }
    }
    
    throw lastError;
  }

  private sleep(ms: number): Promise<void> {
    return new Promise(resolve => setTimeout(resolve, ms));
  }
}
```

---

## Testing Offline-First Applications

### Unit Tests
```typescript
describe('CommandQueue', () => {
  it('should queue command when offline', async () => {
    const queue = new CommandQueue();
    navigator.onLine = false;
    
    await queue.enqueue({
      id: '1',
      type: 'CREATE_USER',
      data: { name: 'John' },
      timestamp: Date.now(),
      synced: false,
      retries: 0
    });
    
    expect(queue.length).toBe(1);
  });

  it('should sync when online', async () => {
    const queue = new CommandQueue();
    navigator.onLine = true;
    
    const command = {
      id: '1',
      type: 'CREATE_USER',
      data: { name: 'John' },
      timestamp: Date.now(),
      synced: false,
      retries: 0
    };
    
    await queue.enqueue(command);
    await queue.syncWhenOnline();
    
    expect(command.synced).toBe(true);
  });
});
```

### Integration Tests
```typescript
describe('Offline-First Sync', () => {
  it('should handle offline then online transition', async () => {
    const app = new OfflineFirstApp();
    
    // Go offline
    navigator.onLine = false;
    window.dispatchEvent(new Event('offline'));
    
    // Make changes
    await app.createUser({ name: 'John' });
    
    // Go online
    navigator.onLine = true;
    window.dispatchEvent(new Event('online'));
    
    // Wait for sync
    await app.waitForSync();
    
    // Verify synced
    const user = await app.getUser('john');
    expect(user.synced).toBe(true);
  });

  it('should resolve conflicts', async () => {
    const app = new OfflineFirstApp();
    
    // Create user locally
    await app.createUser({ id: '1', name: 'John' });
    
    // Simulate server update
    const serverUser = { id: '1', name: 'Jane', version: 2 };
    
    // Sync
    await app.sync();
    
    // Verify conflict resolution
    const resolved = await app.getUser('1');
    expect(resolved.version).toBeGreaterThan(1);
  });
});
```

---

## Language-Specific Implementation

### Flutter (Dart)
```dart
import 'package:sqflite/sqflite.dart';
import 'package:connectivity_plus/connectivity_plus.dart';

class OfflineFirstService {
  late Database _db;
  final Connectivity _connectivity = Connectivity();

  Future<void> init() async {
    _db = await openDatabase('app.db');
    
    _connectivity.onConnectivityChanged.listen((result) {
      if (result == ConnectivityResult.none) {
        _onOffline();
      } else {
        _onOnline();
      }
    });
  }

  Future<void> createUser(User user) async {
    // Store locally
    await _db.insert('users', user.toMap());
    
    // Queue for sync
    await _db.insert('sync_queue', {
      'type': 'CREATE_USER',
      'data': jsonEncode(user),
      'synced': false
    });
    
    // Sync if online
    if (await _isOnline()) {
      await _sync();
    }
  }

  Future<void> _sync() async {
    final queue = await _db.query('sync_queue', where: 'synced = ?', whereArgs: [0]);
    
    for (final item in queue) {
      try {
        await _sendToServer(item);
        await _db.update('sync_queue', {'synced': true}, where: 'id = ?', whereArgs: [item['id']]);
      } catch (e) {
        // Retry later
      }
    }
  }

  Future<bool> _isOnline() async {
    final result = await _connectivity.checkConnectivity();
    return result != ConnectivityResult.none;
  }

  void _onOnline() {
    _sync();
  }

  void _onOffline() {
    // Show offline indicator
  }
}
```

### React Native (TypeScript)
```typescript
import NetInfo from '@react-native-community/netinfo';
import SQLite from 'react-native-sqlite-storage';

class OfflineFirstService {
  private db: SQLite.Database;
  private syncQueue: Command[] = [];

  async init(): Promise<void> {
    this.db = await SQLite.openDatabase({ name: 'app.db' });
    
    NetInfo.addEventListener(state => {
      if (state.isConnected) {
        this.onOnline();
      } else {
        this.onOffline();
      }
    });
  }

  async createUser(user: User): Promise<void> {
    // Store locally
    await this.db.executeSql(
      'INSERT INTO users (id, name, synced) VALUES (?, ?, ?)',
      [user.id, user.name, false]
    );
    
    // Queue for sync
    this.syncQueue.push({
      type: 'CREATE_USER',
      data: user,
      synced: false
    });
    
    // Sync if online
    const netInfo = await NetInfo.fetch();
    if (netInfo.isConnected) {
      await this.sync();
    }
  }

  private async sync(): Promise<void> {
    for (const command of this.syncQueue) {
      try {
        await this.sendToServer(command);
        command.synced = true;
      } catch (error) {
        // Retry later
      }
    }
    
    this.syncQueue = this.syncQueue.filter(cmd => !cmd.synced);
  }

  private onOnline(): void {
    this.sync();
  }

  private onOffline(): void {
    // Show offline indicator
  }
}
```

---

## Monitoring and Debugging

### Sync Status Monitoring
```typescript
class SyncMonitor {
  private metrics = {
    totalCommands: 0,
    syncedCommands: 0,
    failedCommands: 0,
    conflictCount: 0,
    lastSyncTime: 0,
    averageSyncTime: 0
  };

  recordCommand(): void {
    this.metrics.totalCommands++;
  }

  recordSync(duration: number): void {
    this.metrics.syncedCommands++;
    this.metrics.lastSyncTime = Date.now();
    this.updateAverageSyncTime(duration);
  }

  recordFailure(): void {
    this.metrics.failedCommands++;
  }

  recordConflict(): void {
    this.metrics.conflictCount++;
  }

  getMetrics(): typeof this.metrics {
    return { ...this.metrics };
  }

  private updateAverageSyncTime(duration: number): void {
    const total = this.metrics.averageSyncTime * (this.metrics.syncedCommands - 1);
    this.metrics.averageSyncTime = (total + duration) / this.metrics.syncedCommands;
  }
}
```

---

## Related Documents

- [Architecture Standards](../../.ai/control-sack/architecture-standards.md) - Architectural guidance
- [Quality Standards](../../.ai/control-sack/quality-standards.md) - Testing approaches
- [Real-Time Communication](../real-time-communication/unified-standards.md) - Real-time patterns
- [Database Standards](../databases/unified-standards.md) - Database patterns
