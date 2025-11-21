# Offline-First Testing Best Practices

## Introduction

Testing offline-first applications requires a comprehensive approach that goes beyond traditional testing strategies. Offline-first apps must function seamlessly regardless of network conditions, handle data synchronization gracefully, resolve conflicts intelligently, and manage operation queues reliably. This document provides best practices for testing these critical aspects of offline-first applications.

## Core Testing Principles

### 1. Local Storage is the Source of Truth

In offline-first architecture, the local database is the primary data source. All tests should validate that:

- Data is written to local storage first
- UI reads from local storage, not network
- Network operations are secondary and asynchronous
- App remains functional when network is unavailable

### 2. Network is Unreliable by Default

Tests must assume network unreliability:

- Connections can drop at any time
- Requests can timeout or fail
- Responses can be delayed indefinitely
- Bandwidth can vary dramatically

### 3. Conflicts are Inevitable

When multiple clients modify data offline, conflicts will occur. Tests must verify:

- Conflicts are detected reliably
- Resolution strategies work correctly
- Data integrity is maintained
- User experience remains smooth

## Testing Sync Mechanisms

### Pull-Based Sync Testing

Pull-based sync involves the client requesting updates from the server.

#### Basic Pull Sync Test

```typescript
describe('Pull Sync', () => {
  let syncEngine: SyncEngine;
  let localDb: LocalDatabase;
  let apiClient: ApiClient;

  beforeEach(async () => {
    localDb = await createTestDatabase();
    apiClient = createMockApiClient();
    syncEngine = new SyncEngine(localDb, apiClient);
  });

  it('should fetch and store remote changes', async () => {
    // Arrange - setup remote data
    const remoteData = [
      { id: '1', name: 'Item 1', updatedAt: '2024-01-15T10:00:00Z' },
      { id: '2', name: 'Item 2', updatedAt: '2024-01-15T11:00:00Z' }
    ];
    apiClient.setRemoteData(remoteData);

    // Act - perform pull sync
    await syncEngine.pullFromRemote();

    // Assert - verify data stored locally
    const localItems = await localDb.items.getAll();
    expect(localItems).toHaveLength(2);
    expect(localItems[0].name).toBe('Item 1');
    expect(localItems[1].name).toBe('Item 2');
  });

  it('should update existing local items with newer remote data', async () => {
    // Arrange - existing local data
    await localDb.items.create({
      id: '1',
      name: 'Old Name',
      updatedAt: '2024-01-14T10:00:00Z'
    });

    // Remote has newer version
    apiClient.setRemoteData([
      { id: '1', name: 'New Name', updatedAt: '2024-01-15T10:00:00Z' }
    ]);

    // Act
    await syncEngine.pullFromRemote();

    // Assert
    const item = await localDb.items.findById('1');
    expect(item.name).toBe('New Name');
    expect(item.updatedAt).toBe('2024-01-15T10:00:00Z');
  });

  it('should not overwrite local changes with older remote data', async () => {
    // Arrange - newer local data
    await localDb.items.create({
      id: '1',
      name: 'Newer Local',
      updatedAt: '2024-01-16T10:00:00Z'
    });

    // Remote has older version
    apiClient.setRemoteData([
      { id: '1', name: 'Older Remote', updatedAt: '2024-01-15T10:00:00Z' }
    ]);

    // Act
    await syncEngine.pullFromRemote();

    // Assert - local data should be preserved
    const item = await localDb.items.findById('1');
    expect(item.name).toBe('Newer Local');
    expect(item.updatedAt).toBe('2024-01-16T10:00:00Z');
  });
});
```

#### Delta Sync Testing

Delta sync only fetches changes since the last sync, improving performance.

```typescript
describe('Delta Sync', () => {
  it('should only fetch changes since last sync timestamp', async () => {
    // Arrange
    const lastSyncTime = '2024-01-15T10:00:00Z';
    await syncEngine.setLastSyncTimestamp(lastSyncTime);

    const apiSpy = jest.spyOn(apiClient, 'fetchChanges');

    // Act
    await syncEngine.pullFromRemote();

    // Assert - verify API called with correct timestamp
    expect(apiSpy).toHaveBeenCalledWith({ since: lastSyncTime });
  });

  it('should update last sync timestamp after successful sync', async () => {
    // Arrange
    const syncStartTime = new Date().toISOString();

    // Act
    await syncEngine.pullFromRemote();

    // Assert
    const lastSync = await syncEngine.getLastSyncTimestamp();
    expect(new Date(lastSync).getTime()).toBeGreaterThanOrEqual(
      new Date(syncStartTime).getTime()
    );
  });
});
```

### Push-Based Sync Testing

Push-based sync involves the client sending local changes to the server.

```typescript
describe('Push Sync', () => {
  it('should send local changes to remote', async () => {
    // Arrange - create local changes
    await localDb.items.create({
      id: '1',
      name: 'New Item',
      syncStatus: 'pending'
    });

    const apiSpy = jest.spyOn(apiClient, 'pushChanges');

    // Act
    await syncEngine.pushToRemote();

    // Assert
    expect(apiSpy).toHaveBeenCalledWith([
      expect.objectContaining({ id: '1', name: 'New Item' })
    ]);
  });

  it('should mark items as synced after successful push', async () => {
    // Arrange
    await localDb.items.create({
      id: '1',
      name: 'Item',
      syncStatus: 'pending'
    });

    // Act
    await syncEngine.pushToRemote();

    // Assert
    const item = await localDb.items.findById('1');
    expect(item.syncStatus).toBe('synced');
  });

  it('should retry failed pushes', async () => {
    // Arrange
    await localDb.items.create({
      id: '1',
      name: 'Item',
      syncStatus: 'pending'
    });

    apiClient.setFailureMode(true); // First attempt fails

    // Act - first attempt
    await syncEngine.pushToRemote();

    // Assert - still pending
    let item = await localDb.items.findById('1');
    expect(item.syncStatus).toBe('pending');

    // Act - retry with success
    apiClient.setFailureMode(false);
    await syncEngine.pushToRemote();

    // Assert - now synced
    item = await localDb.items.findById('1');
    expect(item.syncStatus).toBe('synced');
  });
});
```

### Bidirectional Sync Testing

Bidirectional sync combines pull and push operations.

```typescript
describe('Bidirectional Sync', () => {
  it('should pull before push to minimize conflicts', async () => {
    const syncOrder: string[] = [];

    jest.spyOn(syncEngine, 'pullFromRemote').mockImplementation(async () => {
      syncOrder.push('pull');
    });

    jest.spyOn(syncEngine, 'pushToRemote').mockImplementation(async () => {
      syncOrder.push('push');
    });

    await syncEngine.sync();

    expect(syncOrder).toEqual(['pull', 'push']);
  });

  it('should handle concurrent local and remote changes', async () => {
    // Arrange - local change
    await localDb.items.create({
      id: '1',
      name: 'Local Version',
      updatedAt: '2024-01-15T10:00:00Z',
      syncStatus: 'pending'
    });

    // Remote has different change
    apiClient.setRemoteData([
      { id: '1', name: 'Remote Version', updatedAt: '2024-01-15T10:00:01Z' }
    ]);

    // Act
    await syncEngine.sync();

    // Assert - conflict should be detected and resolved
    const item = await localDb.items.findById('1');
    expect(item.syncStatus).toBe('synced');
    // Resolution strategy determines final value
  });
});
```

## Simulating Network Conditions

Testing offline-first apps requires simulating various network conditions.

### Network State Detection

```typescript
describe('Network State Detection', () => {
  let networkMonitor: NetworkMonitor;

  beforeEach(() => {
    networkMonitor = new NetworkMonitor();
  });

  it('should detect when network goes offline', async () => {
    const stateChanges: boolean[] = [];
    networkMonitor.onStateChange((isOnline) => {
      stateChanges.push(isOnline);
    });

    // Simulate network going offline
    simulateNetworkChange('offline');

    await waitFor(() => expect(stateChanges).toContain(false));
  });

  it('should detect when network comes back online', async () => {
    simulateNetworkChange('offline');
    await networkMonitor.waitForOffline();

    const stateChanges: boolean[] = [];
    networkMonitor.onStateChange((isOnline) => {
      stateChanges.push(isOnline);
    });

    // Simulate network coming back
    simulateNetworkChange('online');

    await waitFor(() => expect(stateChanges).toContain(true));
  });

  it('should trigger sync when network becomes available', async () => {
    const syncSpy = jest.spyOn(syncEngine, 'sync');

    // Start offline
    simulateNetworkChange('offline');
    await networkMonitor.waitForOffline();

    // Go online
    simulateNetworkChange('online');

    await waitFor(() => expect(syncSpy).toHaveBeenCalled());
  });
});
```

### Simulating Network Failures

```typescript
describe('Network Failure Simulation', () => {
  it('should handle connection timeout', async () => {
    // Arrange
    apiClient.setNetworkDelay(30000); // 30 second delay
    apiClient.setTimeout(5000); // 5 second timeout

    // Act & Assert
    await expect(syncEngine.pullFromRemote())
      .rejects.toThrow('Request timeout');
  });

  it('should handle intermittent connectivity', async () => {
    // Arrange - connection drops mid-request
    let requestCount = 0;
    apiClient.onRequest(() => {
      requestCount++;
      if (requestCount === 1) {
        throw new Error('Connection lost');
      }
    });

    // Act - should retry
    await syncEngine.pullFromRemote();

    // Assert
    expect(requestCount).toBeGreaterThan(1);
  });

  it('should handle slow network conditions', async () => {
    // Arrange - simulate 3G network
    apiClient.setNetworkDelay(2000); // 2 second delay
    apiClient.setBandwidthLimit(100); // 100 KB/s

    const startTime = Date.now();

    // Act
    await syncEngine.pullFromRemote();

    // Assert - should take longer than normal
    const duration = Date.now() - startTime;
    expect(duration).toBeGreaterThan(2000);
  });
});
```

### Platform-Specific Network Simulation

#### Web (Service Worker)

```typescript
// test-utils/network-simulator.ts
export class ServiceWorkerNetworkSimulator {
  async goOffline(): Promise<void> {
    await navigator.serviceWorker.ready;
    const registration = await navigator.serviceWorker.getRegistration();
    await registration?.active?.postMessage({ type: 'SIMULATE_OFFLINE' });
  }

  async goOnline(): Promise<void> {
    await navigator.serviceWorker.ready;
    const registration = await navigator.serviceWorker.getRegistration();
    await registration?.active?.postMessage({ type: 'SIMULATE_ONLINE' });
  }

  async simulateSlowNetwork(delayMs: number): Promise<void> {
    await navigator.serviceWorker.ready;
    const registration = await navigator.serviceWorker.getRegistration();
    await registration?.active?.postMessage({
      type: 'SIMULATE_SLOW_NETWORK',
      delay: delayMs
    });
  }
}

// Usage in tests
describe('Offline Web App', () => {
  const networkSim = new ServiceWorkerNetworkSimulator();

  it('should work offline', async () => {
    await networkSim.goOffline();

    const response = await fetch('/api/items');
    expect(response.ok).toBe(true);

    const data = await response.json();
    expect(data).toBeDefined(); // Served from cache
  });
});
```

#### Mobile (React Native / Flutter)

```typescript
// React Native example
import NetInfo from '@react-native-community/netinfo';

describe('Offline Mobile App', () => {
  it('should detect offline state', async () => {
    // Mock NetInfo
    jest.spyOn(NetInfo, 'fetch').mockResolvedValue({
      isConnected: false,
      isInternetReachable: false,
      type: 'none'
    });

    const isOnline = await networkMonitor.checkConnection();
    expect(isOnline).toBe(false);
  });
});
```

```dart
// Flutter example
void main() {
  testWidgets('should detect offline state', (WidgetTester tester) async {
    // Mock Connectivity
    final connectivity = MockConnectivity();
    when(connectivity.checkConnectivity())
        .thenAnswer((_) async => ConnectivityResult.none);

    final networkMonitor = NetworkMonitor(connectivity);
    final isOnline = await networkMonitor.checkConnection();

    expect(isOnline, false);
  });
}
```

## Testing Conflict Resolution

Conflicts occur when the same data is modified in multiple places while offline.

### Last Write Wins (LWW)

```typescript
describe('Last Write Wins Conflict Resolution', () => {
  it('should keep the most recent change based on timestamp', async () => {
    // Arrange - local change
    await localDb.items.update('1', {
      name: 'Local Change',
      updatedAt: '2024-01-15T10:00:00Z'
    });

    // Remote has newer change
    const remoteItem = {
      id: '1',
      name: 'Remote Change',
      updatedAt: '2024-01-15T11:00:00Z' // 1 hour later
    };

    // Act
    const resolved = await conflictResolver.resolve(
      await localDb.items.findById('1'),
      remoteItem,
      'last-write-wins'
    );

    // Assert - remote wins (newer timestamp)
    expect(resolved.name).toBe('Remote Change');
    expect(resolved.updatedAt).toBe('2024-01-15T11:00:00Z');
  });

  it('should handle identical timestamps with tie-breaker', async () => {
    const timestamp = '2024-01-15T10:00:00Z';

    const localItem = {
      id: '1',
      name: 'Local',
      updatedAt: timestamp,
      deviceId: 'device-A'
    };

    const remoteItem = {
      id: '1',
      name: 'Remote',
      updatedAt: timestamp,
      deviceId: 'device-B'
    };

    // Act - use device ID as tie-breaker
    const resolved = await conflictResolver.resolve(
      localItem,
      remoteItem,
      'last-write-wins'
    );

    // Assert - consistent tie-breaker (e.g., lexicographic)
    expect(resolved.deviceId).toBe('device-A'); // 'A' < 'B'
  });
});
```

### First Write Wins (FWW)

```typescript
describe('First Write Wins Conflict Resolution', () => {
  it('should keep the earliest change', async () => {
    const localItem = {
      id: '1',
      name: 'Local Change',
      createdAt: '2024-01-15T10:00:00Z'
    };

    const remoteItem = {
      id: '1',
      name: 'Remote Change',
      createdAt: '2024-01-15T11:00:00Z'
    };

    // Act
    const resolved = await conflictResolver.resolve(
      localItem,
      remoteItem,
      'first-write-wins'
    );

    // Assert - local wins (earlier timestamp)
    expect(resolved.name).toBe('Local Change');
  });
});
```

### Custom Conflict Resolution

```typescript
describe('Custom Conflict Resolution', () => {
  it('should merge non-conflicting fields', async () => {
    const localItem = {
      id: '1',
      name: 'Local Name',
      description: 'Original description',
      updatedAt: '2024-01-15T10:00:00Z'
    };

    const remoteItem = {
      id: '1',
      name: 'Local Name', // Same
      description: 'Updated description', // Different
      updatedAt: '2024-01-15T11:00:00Z'
    };

    // Act - merge strategy
    const resolved = await conflictResolver.resolve(
      localItem,
      remoteItem,
      'merge'
    );

    // Assert - non-conflicting field merged
    expect(resolved.name).toBe('Local Name');
    expect(resolved.description).toBe('Updated description');
  });

  it('should flag unresolvable conflicts for user review', async () => {
    const localItem = {
      id: '1',
      name: 'Local Name',
      updatedAt: '2024-01-15T10:00:00Z'
    };

    const remoteItem = {
      id: '1',
      name: 'Remote Name',
      updatedAt: '2024-01-15T10:00:01Z'
    };

    // Act
    const result = await conflictResolver.resolve(
      localItem,
      remoteItem,
      'manual'
    );

    // Assert - conflict flagged
    expect(result.status).toBe('conflict');
    expect(result.localVersion).toEqual(localItem);
    expect(result.remoteVersion).toEqual(remoteItem);
  });
});
```

### CRDT-Based Conflict Resolution

```typescript
describe('CRDT Conflict Resolution', () => {
  it('should merge concurrent list additions', async () => {
    // Arrange - both clients add items to a list
    const localList = new LWWSet();
    localList.add('item-A', '2024-01-15T10:00:00Z', 'device-1');
    localList.add('item-B', '2024-01-15T10:01:00Z', 'device-1');

    const remoteList = new LWWSet();
    remoteList.add('item-C', '2024-01-15T10:00:30Z', 'device-2');
    remoteList.add('item-D', '2024-01-15T10:01:30Z', 'device-2');

    // Act - merge CRDTs
    const merged = localList.merge(remoteList);

    // Assert - all items present
    expect(merged.toArray()).toEqual(
      expect.arrayContaining(['item-A', 'item-B', 'item-C', 'item-D'])
    );
  });

  it('should handle concurrent counter increments', async () => {
    // Arrange
    const localCounter = new GCounter();
    localCounter.increment('device-1', 5);

    const remoteCounter = new GCounter();
    remoteCounter.increment('device-2', 3);

    // Act
    const merged = localCounter.merge(remoteCounter);

    // Assert - sum of increments
    expect(merged.value()).toBe(8);
  });
});
```

### Vector Clocks for Conflict Detection

```typescript
describe('Vector Clock Conflict Detection', () => {
  it('should detect concurrent modifications', () => {
    // Arrange
    const clock1 = new VectorClock({ 'device-1': 1, 'device-2': 0 });
    const clock2 = new VectorClock({ 'device-1': 0, 'device-2': 1 });

    // Act
    const comparison = clock1.compare(clock2);

    // Assert - concurrent (neither happened before the other)
    expect(comparison).toBe('concurrent');
  });

  it('should detect causal ordering', () => {
    const clock1 = new VectorClock({ 'device-1': 1, 'device-2': 0 });
    const clock2 = new VectorClock({ 'device-1': 2, 'device-2': 0 });

    const comparison = clock1.compare(clock2);

    // clock1 happened before clock2
    expect(comparison).toBe('before');
  });
});
```

## Testing Queue Management

Operation queues store pending changes when offline.

### Queue Operations

```typescript
describe('Operation Queue', () => {
  let queue: OperationQueue;

  beforeEach(async () => {
    queue = new OperationQueue(await createTestDatabase());
  });

  it('should enqueue operations when offline', async () => {
    // Arrange
    simulateNetworkChange('offline');

    // Act
    await queue.enqueue({
      type: 'create',
      entity: 'items',
      data: { name: 'New Item' }
    });

    // Assert
    const pending = await queue.getPendingOperations();
    expect(pending).toHaveLength(1);
    expect(pending[0].type).toBe('create');
  });

  it('should process queue in FIFO order', async () => {
    // Arrange
    await queue.enqueue({ type: 'create', entity: 'items', data: { id: '1' } });
    await queue.enqueue({ type: 'update', entity: 'items', data: { id: '1' } });
    await queue.enqueue({ type: 'delete', entity: 'items', data: { id: '1' } });

    const processedOrder: string[] = [];
    queue.onProcess((op) => processedOrder.push(op.type));

    // Act
    await queue.processAll();

    // Assert
    expect(processedOrder).toEqual(['create', 'update', 'delete']);
  });

  it('should handle operation failures gracefully', async () => {
    // Arrange
    await queue.enqueue({ type: 'create', entity: 'items', data: { id: '1' } });

    let attemptCount = 0;
    queue.onProcess(async (op) => {
      attemptCount++;
      if (attemptCount < 3) {
        throw new Error('Temporary failure');
      }
    });

    // Act
    await queue.processAll();

    // Assert - retried and eventually succeeded
    expect(attemptCount).toBe(3);
    const pending = await queue.getPendingOperations();
    expect(pending).toHaveLength(0);
  });

  it('should move failed operations to dead letter queue after max retries', async () => {
    // Arrange
    await queue.enqueue({ type: 'create', entity: 'items', data: { id: '1' } });

    queue.onProcess(async () => {
      throw new Error('Permanent failure');
    });

    // Act - process with max 3 retries
    await queue.processAll({ maxRetries: 3 });

    // Assert
    const pending = await queue.getPendingOperations();
    expect(pending).toHaveLength(0);

    const deadLetters = await queue.getDeadLetterQueue();
    expect(deadLetters).toHaveLength(1);
    expect(deadLetters[0].retryCount).toBe(3);
  });
});
```

### Queue Optimization

```typescript
describe('Queue Optimization', () => {
  it('should deduplicate redundant operations', async () => {
    // Arrange - multiple updates to same entity
    await queue.enqueue({ type: 'update', entity: 'items', id: '1', data: { name: 'V1' } });
    await queue.enqueue({ type: 'update', entity: 'items', id: '1', data: { name: 'V2' } });
    await queue.enqueue({ type: 'update', entity: 'items', id: '1', data: { name: 'V3' } });

    // Act - optimize queue
    await queue.optimize();

    // Assert - only last update kept
    const pending = await queue.getPendingOperations();
    expect(pending).toHaveLength(1);
    expect(pending[0].data.name).toBe('V3');
  });

  it('should cancel create-delete pairs', async () => {
    // Arrange
    await queue.enqueue({ type: 'create', entity: 'items', id: '1', data: { name: 'Item' } });
    await queue.enqueue({ type: 'delete', entity: 'items', id: '1' });

    // Act
    await queue.optimize();

    // Assert - both operations cancelled
    const pending = await queue.getPendingOperations();
    expect(pending).toHaveLength(0);
  });

  it('should batch similar operations', async () => {
    // Arrange - multiple creates
    await queue.enqueue({ type: 'create', entity: 'items', data: { name: 'Item 1' } });
    await queue.enqueue({ type: 'create', entity: 'items', data: { name: 'Item 2' } });
    await queue.enqueue({ type: 'create', entity: 'items', data: { name: 'Item 3' } });

    // Act
    const batches = await queue.createBatches({ maxBatchSize: 10 });

    // Assert - single batch for all creates
    expect(batches).toHaveLength(1);
    expect(batches[0].operations).toHaveLength(3);
  });
});
```

### Queue Persistence

```typescript
describe('Queue Persistence', () => {
  it('should persist queue across app restarts', async () => {
    // Arrange
    await queue.enqueue({ type: 'create', entity: 'items', data: { name: 'Item' } });

    // Act - simulate app restart
    const newQueue = new OperationQueue(await createTestDatabase());

    // Assert - queue restored
    const pending = await newQueue.getPendingOperations();
    expect(pending).toHaveLength(1);
  });

  it('should maintain queue order after restart', async () => {
    // Arrange
    await queue.enqueue({ type: 'create', entity: 'items', data: { id: '1' } });
    await queue.enqueue({ type: 'update', entity: 'items', data: { id: '1' } });

    // Act
    const newQueue = new OperationQueue(await createTestDatabase());
    const pending = await newQueue.getPendingOperations();

    // Assert
    expect(pending[0].type).toBe('create');
    expect(pending[1].type).toBe('update');
  });
});
```

## Integration Testing with Local Storage

### SQLite Testing (Mobile/Desktop)

```typescript
describe('SQLite Local Storage', () => {
  let db: SQLiteDatabase;

  beforeEach(async () => {
    db = await SQLiteDatabase.open(':memory:'); // In-memory for tests
    await db.migrate();
  });

  afterEach(async () => {
    await db.close();
  });

  it('should store and retrieve data', async () => {
    // Arrange
    const item = { id: '1', name: 'Test Item', createdAt: new Date() };

    // Act
    await db.items.insert(item);
    const retrieved = await db.items.findById('1');

    // Assert
    expect(retrieved).toEqual(item);
  });

  it('should handle transactions correctly', async () => {
    // Arrange
    const items = [
      { id: '1', name: 'Item 1' },
      { id: '2', name: 'Item 2' }
    ];

    // Act
    await db.transaction(async (tx) => {
      for (const item of items) {
        await tx.items.insert(item);
      }
    });

    // Assert
    const count = await db.items.count();
    expect(count).toBe(2);
  });

  it('should rollback on transaction failure', async () => {
    // Arrange
    await db.items.insert({ id: '1', name: 'Existing' });

    // Act - transaction that fails
    try {
      await db.transaction(async (tx) => {
        await tx.items.insert({ id: '2', name: 'New' });
        throw new Error('Simulated failure');
      });
    } catch (e) {
      // Expected
    }

    // Assert - rollback occurred
    const count = await db.items.count();
    expect(count).toBe(1); // Only original item
  });

  it('should handle concurrent writes', async () => {
    // Act - multiple concurrent inserts
    await Promise.all([
      db.items.insert({ id: '1', name: 'Item 1' }),
      db.items.insert({ id: '2', name: 'Item 2' }),
      db.items.insert({ id: '3', name: 'Item 3' })
    ]);

    // Assert
    const count = await db.items.count();
    expect(count).toBe(3);
  });
});
```

### IndexedDB Testing (Web)

```typescript
describe('IndexedDB Local Storage', () => {
  let db: IDBDatabase;

  beforeEach(async () => {
    // Use fake-indexeddb for testing
    const { default: FDBFactory } = await import('fake-indexeddb');
    const request = new FDBFactory().open('test-db', 1);

    request.onupgradeneeded = () => {
      db = request.result;
      db.createObjectStore('items', { keyPath: 'id' });
    };

    await new Promise((resolve) => {
      request.onsuccess = () => {
        db = request.result;
        resolve(undefined);
      };
    });
  });

  afterEach(() => {
    db.close();
  });

  it('should store and retrieve data', async () => {
    // Arrange
    const item = { id: '1', name: 'Test Item' };

    // Act
    await new Promise((resolve, reject) => {
      const tx = db.transaction('items', 'readwrite');
      const store = tx.objectStore('items');
      const request = store.add(item);
      request.onsuccess = resolve;
      request.onerror = reject;
    });

    const retrieved = await new Promise((resolve, reject) => {
      const tx = db.transaction('items', 'readonly');
      const store = tx.objectStore('items');
      const request = store.get('1');
      request.onsuccess = () => resolve(request.result);
      request.onerror = reject;
    });

    // Assert
    expect(retrieved).toEqual(item);
  });

  it('should handle quota exceeded errors', async () => {
    // Arrange - create large data
    const largeData = new Array(1000000).fill('x').join('');

    // Act & Assert
    await expect(async () => {
      for (let i = 0; i < 1000; i++) {
        await new Promise((resolve, reject) => {
          const tx = db.transaction('items', 'readwrite');
          const store = tx.objectStore('items');
          const request = store.add({ id: `${i}`, data: largeData });
          request.onsuccess = resolve;
          request.onerror = reject;
        });
      }
    }).rejects.toThrow(); // QuotaExceededError
  });
});
```

### Storage Migration Testing

```typescript
describe('Storage Migration', () => {
  it('should migrate from v1 to v2 schema', async () => {
    // Arrange - create v1 database
    const v1Db = await createDatabase('test-db', 1, (db) => {
      db.createObjectStore('items', { keyPath: 'id' });
    });

    await v1Db.items.add({ id: '1', name: 'Item' });
    v1Db.close();

    // Act - open with v2 schema (adds new field)
    const v2Db = await createDatabase('test-db', 2, (db, oldVersion) => {
      if (oldVersion < 2) {
        const store = db.transaction.objectStore('items');
        // Migration: add 'category' field with default value
        store.openCursor().onsuccess = (event) => {
          const cursor = event.target.result;
          if (cursor) {
            const item = cursor.value;
            item.category = 'default';
            cursor.update(item);
            cursor.continue();
          }
        };
      }
    });

    // Assert
    const item = await v2Db.items.get('1');
    expect(item.category).toBe('default');
  });
});
```

## End-to-End Offline Scenarios

### Complete Offline Journey

```typescript
describe('Complete Offline Journey', () => {
  it('should handle full offline workflow', async () => {
    // 1. Start online, load initial data
    const app = await createTestApp();
    await app.sync();

    let items = await app.getItems();
    expect(items).toHaveLength(5); // Initial data

    // 2. Go offline
    simulateNetworkChange('offline');

    // 3. Create new item offline
    await app.createItem({ name: 'Offline Item' });

    items = await app.getItems();
    expect(items).toHaveLength(6);

    // 4. Update existing item offline
    await app.updateItem('1', { name: 'Updated Offline' });

    // 5. Delete item offline
    await app.deleteItem('2');

    items = await app.getItems();
    expect(items).toHaveLength(5);

    // 6. Verify operations queued
    const pending = await app.getPendingOperations();
    expect(pending).toHaveLength(3); // create, update, delete

    // 7. Go back online
    simulateNetworkChange('online');

    // 8. Sync should process queue
    await app.sync();

    // 9. Verify all operations synced
    const stillPending = await app.getPendingOperations();
    expect(stillPending).toHaveLength(0);

    // 10. Verify server has changes
    const serverItems = await apiClient.getItems();
    expect(serverItems.find(i => i.name === 'Offline Item')).toBeDefined();
    expect(serverItems.find(i => i.id === '1')?.name).toBe('Updated Offline');
    expect(serverItems.find(i => i.id === '2')).toBeUndefined();
  });
});
```

### Conflict Resolution Journey

```typescript
describe('Conflict Resolution Journey', () => {
  it('should resolve conflicts during sync', async () => {
    const app = await createTestApp();

    // 1. Start with synced data
    await app.sync();

    // 2. Go offline
    simulateNetworkChange('offline');

    // 3. Modify item locally
    await app.updateItem('1', { name: 'Local Change' });

    // 4. Simulate remote change (another user)
    await apiClient.updateItem('1', { name: 'Remote Change' });

    // 5. Go back online
    simulateNetworkChange('online');

    // 6. Sync triggers conflict detection
    await app.sync();

    // 7. Verify conflict resolved (based on strategy)
    const item = await app.getItem('1');
    expect(item.name).toBeDefined(); // Resolved to one version

    // 8. Check if conflict was logged
    const conflicts = await app.getConflictLog();
    expect(conflicts).toHaveLength(1);
    expect(conflicts[0].itemId).toBe('1');
  });
});
```

### Multi-Device Sync Journey

```typescript
describe('Multi-Device Sync Journey', () => {
  it('should sync changes across multiple devices', async () => {
    // Setup two devices
    const device1 = await createTestApp('device-1');
    const device2 = await createTestApp('device-2');

    // 1. Both devices start synced
    await device1.sync();
    await device2.sync();

    // 2. Device 1 goes offline and makes changes
    simulateNetworkChange('offline', 'device-1');
    await device1.createItem({ name: 'From Device 1' });

    // 3. Device 2 stays online and makes changes
    await device2.createItem({ name: 'From Device 2' });
    await device2.sync(); // Syncs immediately

    // 4. Device 1 comes back online
    simulateNetworkChange('online', 'device-1');
    await device1.sync();

    // 5. Both devices should have all items
    const items1 = await device1.getItems();
    const items2 = await device2.getItems();

    expect(items1).toHaveLength(items2.length);
    expect(items1.find(i => i.name === 'From Device 1')).toBeDefined();
    expect(items1.find(i => i.name === 'From Device 2')).toBeDefined();
    expect(items2.find(i => i.name === 'From Device 1')).toBeDefined();
    expect(items2.find(i => i.name === 'From Device 2')).toBeDefined();
  });
});
```

## Testing Best Practices

### 1. Test Isolation

```typescript
// ✅ Good - isolated test database
beforeEach(async () => {
  db = await createTestDatabase(':memory:');
});

afterEach(async () => {
  await db.close();
});

// ❌ Bad - shared database
const db = await createTestDatabase('shared.db'); // Reused across tests
```

### 2. Deterministic Tests

```typescript
// ✅ Good - controlled timestamps
const mockDate = new Date('2024-01-15T10:00:00Z');
jest.useFakeTimers();
jest.setSystemTime(mockDate);

// ❌ Bad - non-deterministic
const item = { createdAt: new Date() }; // Different every run
```

### 3. Test Real Scenarios

```typescript
// ✅ Good - realistic offline scenario
it('should handle intermittent connectivity', async () => {
  simulateNetworkChange('offline');
  await app.createItem({ name: 'Item 1' });

  simulateNetworkChange('online');
  await wait(100); // Brief connection

  simulateNetworkChange('offline');
  await app.createItem({ name: 'Item 2' });

  simulateNetworkChange('online');
  await app.sync();

  expect(await app.getItems()).toHaveLength(2);
});

// ❌ Bad - unrealistic perfect conditions
it('should sync', async () => {
  await app.sync(); // Assumes perfect network
});
```

### 4. Test Error Paths

```typescript
// ✅ Good - test failure scenarios
it('should handle sync failure gracefully', async () => {
  apiClient.setFailureMode(true);

  await expect(app.sync()).rejects.toThrow();

  // Verify app still functional
  const items = await app.getItems();
  expect(items).toBeDefined();
});

// ❌ Bad - only happy path
it('should sync successfully', async () => {
  await app.sync();
  expect(true).toBe(true);
});
```

### 5. Use Test Helpers

```typescript
// test-helpers/offline-helpers.ts
export async function createOfflineScenario(app: App) {
  simulateNetworkChange('offline');
  await app.createItem({ name: 'Offline Item' });
  return app;
}

export async function waitForSync(app: App, timeout = 5000) {
  const start = Date.now();
  while (await app.hasPendingOperations()) {
    if (Date.now() - start > timeout) {
      throw new Error('Sync timeout');
    }
    await wait(100);
  }
}

// Usage
it('should sync after coming online', async () => {
  await createOfflineScenario(app);
  simulateNetworkChange('online');
  await waitForSync(app);

  expect(await app.hasPendingOperations()).toBe(false);
});
```

## Platform-Specific Testing Considerations

### Web (IndexedDB + Service Workers)

```typescript
describe('Web Offline-First', () => {
  beforeEach(async () => {
    // Register service worker
    await navigator.serviceWorker.register('/sw.js');
    await navigator.serviceWorker.ready;
  });

  it('should cache API responses', async () => {
    // First request - goes to network
    await fetch('/api/items');

    // Go offline
    await simulateOffline();

    // Second request - served from cache
    const response = await fetch('/api/items');
    expect(response.ok).toBe(true);
  });
});
```

### Mobile (React Native)

```typescript
describe('React Native Offline-First', () => {
  it('should use AsyncStorage for persistence', async () => {
    // Mock AsyncStorage
    const mockStorage = new MockAsyncStorage();
    AsyncStorage.setMock(mockStorage);

    await app.saveItem({ id: '1', name: 'Item' });

    const stored = await mockStorage.getItem('items');
    expect(JSON.parse(stored)).toContainEqual(
      expect.objectContaining({ id: '1' })
    );
  });
});
```

### Mobile (Flutter)

```dart
void main() {
  testWidgets('should use Drift for persistence', (WidgetTester tester) async {
    // Create in-memory database for testing
    final database = AppDatabase(NativeDatabase.memory());

    final item = Item(id: 1, name: 'Test Item');
    await database.itemDao.insertItem(item);

    final retrieved = await database.itemDao.getItem(1);
    expect(retrieved?.name, 'Test Item');

    await database.close();
  });
}
```

### Desktop (Rust + SQLite)

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_offline_storage() {
        // Create in-memory database
        let db = Database::open(":memory:").await.unwrap();

        let item = Item {
            id: 1,
            name: "Test Item".to_string(),
        };

        db.items().insert(&item).await.unwrap();

        let retrieved = db.items().find_by_id(1).await.unwrap();
        assert_eq!(retrieved.name, "Test Item");
    }
}
```

## Performance Testing for Offline-First

### Sync Performance

```typescript
describe('Sync Performance', () => {
  it('should sync 1000 items in under 5 seconds', async () => {
    // Arrange
    const items = Array.from({ length: 1000 }, (_, i) => ({
      id: `${i}`,
      name: `Item ${i}`
    }));

    for (const item of items) {
      await localDb.items.create(item);
    }

    // Act
    const start = performance.now();
    await syncEngine.pushToRemote();
    const duration = performance.now() - start;

    // Assert
    expect(duration).toBeLessThan(5000);
  });

  it('should handle large payloads efficiently', async () => {
    // Arrange - 10MB of data
    const largeItem = {
      id: '1',
      data: new Array(10 * 1024 * 1024).fill('x').join('')
    };

    await localDb.items.create(largeItem);

    // Act & Assert - should not crash or timeout
    await expect(syncEngine.pushToRemote()).resolves.not.toThrow();
  });
});
```

### Storage Performance

```typescript
describe('Storage Performance', () => {
  it('should handle 10000 writes efficiently', async () => {
    const start = performance.now();

    for (let i = 0; i < 10000; i++) {
      await localDb.items.create({ id: `${i}`, name: `Item ${i}` });
    }

    const duration = performance.now() - start;

    // Should complete in reasonable time
    expect(duration).toBeLessThan(10000); // 10 seconds
  });

  it('should query large datasets efficiently', async () => {
    // Arrange - 10000 items
    for (let i = 0; i < 10000; i++) {
      await localDb.items.create({ id: `${i}`, name: `Item ${i}` });
    }

    // Act
    const start = performance.now();
    const results = await localDb.items.where('name').startsWith('Item 5');
    const duration = performance.now() - start;

    // Assert
    expect(duration).toBeLessThan(100); // 100ms
    expect(results.length).toBeGreaterThan(0);
  });
});
```

## Monitoring and Debugging Tests

### Logging Sync Events

```typescript
describe('Sync Event Logging', () => {
  it('should log sync events for debugging', async () => {
    const events: string[] = [];

    syncEngine.on('sync:start', () => events.push('start'));
    syncEngine.on('sync:pull', () => events.push('pull'));
    syncEngine.on('sync:push', () => events.push('push'));
    syncEngine.on('sync:complete', () => events.push('complete'));

    await syncEngine.sync();

    expect(events).toEqual(['start', 'pull', 'push', 'complete']);
  });
});
```

### Debugging Conflict Resolution

```typescript
describe('Conflict Resolution Debugging', () => {
  it('should provide detailed conflict information', async () => {
    const conflicts: ConflictInfo[] = [];

    conflictResolver.on('conflict', (info) => conflicts.push(info));

    // Create conflict scenario
    await localDb.items.update('1', { name: 'Local' });
    apiClient.setRemoteData([{ id: '1', name: 'Remote' }]);

    await syncEngine.sync();

    expect(conflicts).toHaveLength(1);
    expect(conflicts[0]).toMatchObject({
      itemId: '1',
      localVersion: expect.objectContaining({ name: 'Local' }),
      remoteVersion: expect.objectContaining({ name: 'Remote' }),
      resolution: expect.any(String)
    });
  });
});
```

## Rust Offline-First Testing

Rust's type system and async capabilities make testing offline-first applications robust and reliable.

### Testing Sync with Tokio

```rust
#[tokio::test]
async fn test_bidirectional_sync() {
    // Arrange
    let local_db = setup_test_database().await;
    let api_client = Arc::new(MockApiClient::new());
    let sync_engine = SyncEngine::new(local_db.clone(), api_client.clone());
    
    // Create local change
    local_db.create_task("Local Task").await.unwrap();
    
    // Set remote data
    api_client.set_remote_data(vec![
        Task { id: "2".to_string(), title: "Remote Task".to_string() }
    ]);
    
    // Act
    sync_engine.sync().await.unwrap();
    
    // Assert - both local and remote data present
    let tasks = local_db.get_all_tasks().await.unwrap();
    assert_eq!(tasks.len(), 2);
}
```

### Testing Conflict Resolution

```rust
#[test]
fn test_last_write_wins_conflict_resolution() {
    let local = Task {
        id: "1".to_string(),
        title: "Local".to_string(),
        modified_at: 1000,
    };
    
    let remote = Task {
        id: "1".to_string(),
        title: "Remote".to_string(),
        modified_at: 2000,
    };
    
    let resolver = LastWriteWinsResolver;
    let resolved = resolver.resolve(&local, &remote).unwrap();
    
    assert_eq!(resolved.title, "Remote");
    assert_eq!(resolved.modified_at, 2000);
}
```

### Testing Operation Queue

```rust
#[tokio::test]
async fn test_operation_queue_processing() {
    let queue = OperationQueue::new(setup_test_database().await);
    
    // Enqueue operations
    queue.enqueue(&QueuedOperation {
        operation_type: "create".to_string(),
        entity_id: "1".to_string(),
        payload: "{}".to_string(),
        retry_count: 0,
    }).await.unwrap();
    
    // Process queue
    queue.process_all(3).await.unwrap();
    
    // Verify queue is empty
    let pending = queue.get_pending().await.unwrap();
    assert_eq!(pending.len(), 0);
}
```

### Simulating Network Conditions

```rust
#[tokio::test]
async fn test_offline_operation() {
    let network = MockNetworkMonitor::new();
    network.set_offline();
    
    let sync_engine = SyncEngine::new(
        setup_test_database().await,
        Arc::new(MockApiClient::new()),
    );
    
    // Should queue operation instead of syncing
    sync_engine.create_task("Offline Task").await.unwrap();
    
    let pending = sync_engine.get_pending_operations().await.unwrap();
    assert_eq!(pending.len(), 1);
}
```

For comprehensive Rust offline-first testing patterns, see [testing/rust/](../../testing/rust/).

## Summary

Testing offline-first applications requires:

1. **Comprehensive Sync Testing**: Pull, push, and bidirectional sync with various scenarios
2. **Network Simulation**: Offline, slow, intermittent, and failure conditions
3. **Conflict Resolution**: LWW, FWW, custom strategies, CRDTs, and vector clocks
4. **Queue Management**: FIFO processing, retries, dead letter queues, and optimization
5. **Local Storage Integration**: SQLite, IndexedDB, and platform-specific storage
6. **End-to-End Scenarios**: Complete offline journeys, conflict resolution, and multi-device sync
7. **Performance Testing**: Sync speed, storage efficiency, and large dataset handling
8. **Platform-Specific Considerations**: Web, mobile, and desktop testing approaches

Remember: **Offline-first apps must work perfectly offline**. Test extensively with the network disabled, not just with mocked responses.
