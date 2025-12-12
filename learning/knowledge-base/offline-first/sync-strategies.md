# Offline-First Sync Strategies Guide

## Overview

This guide provides practical strategies for implementing synchronization in offline-first applications. It covers pull-based sync, push-based sync, bidirectional sync, delta optimization, and network-aware syncing with implementation examples across multiple platforms.

## Table of Contents

1. [Sync Fundamentals](#sync-fundamentals)
2. [Pull-Based Sync](#pull-based-sync)
3. [Push-Based Sync](#push-based-sync)
4. [Bidirectional Sync](#bidirectional-sync)
5. [Delta Sync Optimization](#delta-sync-optimization)
6. [Batch Operations](#batch-operations)
7. [Network-Aware Syncing](#network-aware-syncing)
8. [Implementation Examples](#implementation-examples)

## Sync Fundamentals

### Core Concepts

**Sync Direction:**

- **Pull**: Client fetches data from server
- **Push**: Client sends data to server
- **Bidirectional**: Both pull and push

**Sync Triggers:**

- **Manual**: User-initiated
- **Automatic**: Time-based or event-based
- **Opportunistic**: When network becomes available

**Sync Scope:**

- **Full Sync**: All data
- **Incremental Sync**: Only changes since last sync
- **Selective Sync**: User-chosen data subsets

### Sync Architecture

```
┌─────────────────────────────────────────┐
│           Client Application            │
│                                         │
│  ┌───────────────────────────────────┐  │
│  │        Sync Engine                │  │
│  │  ┌─────────────┐  ┌────────────┐  │  │
│  │  │ Sync Queue  │  │ Conflict   │  │  │
│  │  │             │  │ Resolver   │  │  │
│  │  └─────────────┘  └────────────┘  │  │
│  └───────────────────────────────────┘  │
│                  │                      │
│  ┌───────────────▼───────────────────┐  │
│  │      Local Storage (SQLite)       │  │
│  └───────────────────────────────────┘  │
└──────────────────┬──────────────────────┘
                   │ Network
┌──────────────────▼──────────────────────┐
│            Server API                   │
│  ┌───────────────────────────────────┐  │
│  │      Database (PostgreSQL)        │  │
│  └───────────────────────────────────┘  │
└─────────────────────────────────────────┘
```

## Pull-Based Sync

### Strategy 1: Polling

Client periodically checks for updates.

**Pros:**

- Simple to implement
- Works with any server

**Cons:**

- Inefficient (many empty responses)
- Delayed updates
- Battery drain on mobile

**TypeScript Implementation:**

```typescript
// infrastructure/sync/PollingSync.ts
export class PollingSync {
    private intervalId: NodeJS.Timeout | null = null;
    
    constructor(
        private readonly apiClient: ApiClient,
        private readonly localRepository: LocalRepository,
        private readonly pollInterval: number = 30000 // 30 seconds
    ) {}
    
    start(): void {
        if (this.intervalId) return;
        
        // Initial sync
        this.pullUpdates();
        
        // Schedule periodic sync
        this.intervalId = setInterval(() => {
            this.pullUpdates();
        }, this.pollInterval);
    }
    
    stop(): void {
        if (this.intervalId) {
            clearInterval(this.intervalId);
            this.intervalId = null;
        }
    }
    
    private async pullUpdates(): Promise<void> {
        try {
            // Get last sync timestamp
            const lastSync = await this.localRepository.getLastSyncTime();
            
            // Fetch updates from server
            const updates = await this.apiClient.getUpdatesSince(lastSync);
            
            // Apply updates to local storage
            for (const update of updates) {
                await this.localRepository.applyUpdate(update);
            }
            
            // Update last sync timestamp
            await this.localRepository.setLastSyncTime(new Date());
            
        } catch (error) {
            console.error('Pull sync failed:', error);
            // Will retry on next interval
        }
    }
}
```

**Dart/Flutter Implementation:**

```dart
// infrastructure/sync/polling_sync.dart
import 'dart:async';

class PollingSync {
  final ApiClient _apiClient;
  final LocalRepository _localRepository;
  final Duration _pollInterval;
  Timer? _timer;
  
  PollingSync({
    required ApiClient apiClient,
    required LocalRepository localRepository,
    Duration pollInterval = const Duration(seconds: 30),
  })  : _apiClient = apiClient,
        _localRepository = localRepository,
        _pollInterval = pollInterval;
  
  void start() {
    if (_timer != null) return;
    
    // Initial sync
    _pullUpdates();
    
    // Schedule periodic sync
    _timer = Timer.periodic(_pollInterval, (_) => _pullUpdates());
  }
  
  void stop() {
    _timer?.cancel();
    _timer = null;
  }
  
  Future<void> _pullUpdates() async {
    try {
      // Get last sync timestamp
      final lastSync = await _localRepository.getLastSyncTime();
      
      // Fetch updates from server
      final updates = await _apiClient.getUpdatesSince(lastSync);
      
      // Apply updates to local storage
      for (final update in updates) {
        await _localRepository.applyUpdate(update);
      }
      
      // Update last sync timestamp
      await _localRepository.setLastSyncTime(DateTime.now());
      
    } catch (e) {
      print('Pull sync failed: $e');
      // Will retry on next interval
    }
  }
}
```

### Strategy 2: Long-Polling

Client keeps connection open until server has updates.

**Pros:**

- Near real-time updates
- More efficient than polling

**Cons:**

- Requires server support
- Connection management complexity

**TypeScript Implementation:**

```typescript
// infrastructure/sync/LongPollingSync.ts
export class LongPollingSync {
    private isRunning = false;
    
    constructor(
        private readonly apiClient: ApiClient,
        private readonly localRepository: LocalRepository,
        private readonly timeout: number = 60000 // 60 seconds
    ) {}
    
    async start(): Promise<void> {
        this.isRunning = true;
        
        while (this.isRunning) {
            try {
                await this.longPoll();
            } catch (error) {
                console.error('Long poll failed:', error);
                // Wait before retrying
                await this.sleep(5000);
            }
        }
    }
    
    stop(): void {
        this.isRunning = false;
    }
    
    private async longPoll(): Promise<void> {
        const lastSync = await this.localRepository.getLastSyncTime();
        
        // Server holds connection until updates available or timeout
        const updates = await this.apiClient.longPollUpdates(
            lastSync,
            this.timeout
        );
        
        if (updates.length > 0) {
            // Apply updates
            for (const update of updates) {
                await this.localRepository.applyUpdate(update);
            }
            
            await this.localRepository.setLastSyncTime(new Date());
        }
    }
    
    private sleep(ms: number): Promise<void> {
        return new Promise(resolve => setTimeout(resolve, ms));
    }
}
```

### Strategy 3: Webhooks

Server pushes updates to client via HTTP callbacks.

**Pros:**

- Real-time updates
- Efficient

**Cons:**

- Requires publicly accessible client endpoint
- Not suitable for mobile apps
- Complex setup

**Use Case**: Server-to-server sync, web applications with service workers

**TypeScript Service Worker:**

```typescript
// service-worker.ts
self.addEventListener('push', (event: PushEvent) => {
    const data = event.data?.json();
    
    event.waitUntil(
        // Store update in IndexedDB
        storeUpdate(data).then(() => {
            // Notify all clients
            return self.clients.matchAll().then(clients => {
                clients.forEach(client => {
                    client.postMessage({
                        type: 'SYNC_UPDATE',
                        data: data
                    });
                });
            });
        })
    );
});

async function storeUpdate(update: any): Promise<void> {
    const db = await openDB('app-db', 1);
    await db.put('updates', update);
}
```

### Strategy 4: Server-Sent Events (SSE)

Server pushes updates over persistent HTTP connection.

**Pros:**

- Real-time updates
- Simpler than WebSockets
- Auto-reconnection

**Cons:**

- One-way only (server to client)
- Limited browser support

**TypeScript Implementation:**

```typescript
// infrastructure/sync/SSESync.ts
export class SSESync {
    private eventSource: EventSource | null = null;
    
    constructor(
        private readonly apiUrl: string,
        private readonly localRepository: LocalRepository
    ) {}
    
    start(): void {
        if (this.eventSource) return;
        
        const lastSync = await this.localRepository.getLastSyncTime();
        const url = `${this.apiUrl}/events?since=${lastSync.toISOString()}`;
        
        this.eventSource = new EventSource(url);
        
        this.eventSource.addEventListener('update', async (event) => {
            const update = JSON.parse(event.data);
            await this.localRepository.applyUpdate(update);
            await this.localRepository.setLastSyncTime(new Date());
        });
        
        this.eventSource.addEventListener('error', (error) => {
            console.error('SSE error:', error);
            // EventSource auto-reconnects
        });
    }
    
    stop(): void {
        if (this.eventSource) {
            this.eventSource.close();
            this.eventSource = null;
        }
    }
}
```

## Push-Based Sync

### Strategy 1: Background Jobs

Queue local changes and sync when possible.

**Kotlin Implementation:**

```kotlin
// infrastructure/sync/BackgroundSyncWorker.kt
package com.example.infrastructure.sync

import android.content.Context
import androidx.work.*
import com.example.domain.repositories.SyncQueueRepository
import com.example.infrastructure.api.ApiClient
import java.util.concurrent.TimeUnit

class BackgroundSyncWorker(
    context: Context,
    params: WorkerParameters,
    private val syncQueue: SyncQueueRepository,
    private val apiClient: ApiClient
) : CoroutineWorker(context, params) {
    
    override suspend fun doWork(): Result {
        return try {
            // Get pending operations from queue
            val pendingOps = syncQueue.getPendingOperations()
            
            if (pendingOps.isEmpty()) {
                return Result.success()
            }
            
            // Push each operation to server
            for (operation in pendingOps) {
                when (operation.type) {
                    OperationType.CREATE -> {
                        apiClient.create(operation.entity, operation.data)
                    }
                    OperationType.UPDATE -> {
                        apiClient.update(operation.entity, operation.id, operation.data)
                    }
                    OperationType.DELETE -> {
                        apiClient.delete(operation.entity, operation.id)
                    }
                }
                
                // Mark as synced
                syncQueue.markAsSynced(operation.id)
            }
            
            Result.success()
            
        } catch (e: Exception) {
            // Retry with exponential backoff
            Result.retry()
        }
    }
    
    companion object {
        fun schedule(context: Context) {
            val constraints = Constraints.Builder()
                .setRequiredNetworkType(NetworkType.CONNECTED)
                .build()
            
            val syncRequest = PeriodicWorkRequestBuilder<BackgroundSyncWorker>(
                15, TimeUnit.MINUTES
            )
                .setConstraints(constraints)
                .setBackoffCriteria(
                    BackoffPolicy.EXPONENTIAL,
                    WorkRequest.MIN_BACKOFF_MILLIS,
                    TimeUnit.MILLISECONDS
                )
                .build()
            
            WorkManager.getInstance(context)
                .enqueueUniquePeriodicWork(
                    "sync-worker",
                    ExistingPeriodicWorkPolicy.KEEP,
                    syncRequest
                )
        }
    }
}
```

### Strategy 2: Service Workers (Web)

Background sync for web applications.

**TypeScript Implementation:**

```typescript
// service-worker.ts
self.addEventListener('sync', (event: SyncEvent) => {
    if (event.tag === 'sync-operations') {
        event.waitUntil(syncPendingOperations());
    }
});

async function syncPendingOperations(): Promise<void> {
    const db = await openDB('app-db', 1);
    const operations = await db.getAll('sync-queue');
    
    for (const operation of operations) {
        try {
            await fetch(`/api/${operation.entity}`, {
                method: operation.method,
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(operation.data)
            });
            
            // Remove from queue on success
            await db.delete('sync-queue', operation.id);
            
        } catch (error) {
            console.error('Sync failed for operation:', operation.id, error);
            // Keep in queue for retry
        }
    }
}

// In application code
async function queueOperation(operation: Operation): Promise<void> {
    const db = await openDB('app-db', 1);
    await db.add('sync-queue', operation);
    
    // Request background sync
    if ('serviceWorker' in navigator && 'sync' in registration) {
        const registration = await navigator.serviceWorker.ready;
        await registration.sync.register('sync-operations');
    }
}
```

## Bidirectional Sync

### Full Bidirectional Sync

Combines pull and push strategies.

**TypeScript Implementation:**

```typescript
// infrastructure/sync/BidirectionalSync.ts
export class BidirectionalSync {
    constructor(
        private readonly apiClient: ApiClient,
        private readonly localRepository: LocalRepository,
        private readonly syncQueue: SyncQueue,
        private readonly conflictResolver: ConflictResolver
    ) {}
    
    async sync(): Promise<SyncResult> {
        const result: SyncResult = {
            pushed: 0,
            pulled: 0,
            conflicts: 0
        };
        
        try {
            // Step 1: Push local changes
            result.pushed = await this.pushChanges();
            
            // Step 2: Pull remote changes
            result.pulled = await this.pullChanges();
            
            // Step 3: Resolve conflicts
            result.conflicts = await this.resolveConflicts();
            
            return result;
            
        } catch (error) {
            console.error('Sync failed:', error);
            throw error;
        }
    }
    
    private async pushChanges(): Promise<number> {
        const pendingOps = await this.syncQueue.getPendingOperations();
        let pushed = 0;
        
        for (const operation of pendingOps) {
            try {
                await this.apiClient.applyOperation(operation);
                await this.syncQueue.markAsSynced(operation.id);
                pushed++;
            } catch (error) {
                if (error instanceof ConflictError) {
                    // Mark for conflict resolution
                    await this.syncQueue.markAsConflicted(operation.id, error.serverVersion);
                } else {
                    throw error;
                }
            }
        }
        
        return pushed;
    }
    
    private async pullChanges(): Promise<number> {
        const lastSync = await this.localRepository.getLastSyncTime();
        const updates = await this.apiClient.getUpdatesSince(lastSync);
        
        for (const update of updates) {
            const localVersion = await this.localRepository.getVersion(update.id);
            
            if (localVersion && localVersion !== update.version) {
                // Conflict detected
                await this.conflictResolver.queueConflict({
                    localVersion,
                    remoteVersion: update
                });
            } else {
                // No conflict, apply update
                await this.localRepository.applyUpdate(update);
            }
        }
        
        await this.localRepository.setLastSyncTime(new Date());
        return updates.length;
    }
    
    private async resolveConflicts(): Promise<number> {
        const conflicts = await this.conflictResolver.getPendingConflicts();
        
        for (const conflict of conflicts) {
            const resolution = await this.conflictResolver.resolve(conflict);
            await this.localRepository.applyUpdate(resolution);
        }
        
        return conflicts.length;
    }
}
```

## Delta Sync Optimization

### Strategy: Only Sync Changes

Instead of syncing entire records, sync only changed fields.

**TypeScript Implementation:**

```typescript
// infrastructure/sync/DeltaSync.ts
export interface Delta {
    id: string;
    entity: string;
    changes: Record<string, any>;
    version: number;
    timestamp: Date;
}

export class DeltaSync {
    constructor(
        private readonly apiClient: ApiClient,
        private readonly localRepository: LocalRepository
    ) {}
    
    async pullDeltas(): Promise<void> {
        const lastSync = await this.localRepository.getLastSyncTime();
        
        // Fetch only deltas (changed fields) since last sync
        const deltas = await this.apiClient.getDeltas(lastSync);
        
        for (const delta of deltas) {
            await this.applyDelta(delta);
        }
        
        await this.localRepository.setLastSyncTime(new Date());
    }
    
    private async applyDelta(delta: Delta): Promise<void> {
        const existing = await this.localRepository.findById(delta.entity, delta.id);
        
        if (!existing) {
            // New record, fetch full data
            const full = await this.apiClient.getById(delta.entity, delta.id);
            await this.localRepository.save(delta.entity, full);
        } else {
            // Apply only changed fields
            const updated = { ...existing, ...delta.changes };
            await this.localRepository.update(delta.entity, delta.id, updated);
        }
    }
    
    async pushDeltas(): Promise<void> {
        const pendingChanges = await this.localRepository.getPendingChanges();
        
        for (const change of pendingChanges) {
            // Send only changed fields
            const delta: Delta = {
                id: change.id,
                entity: change.entity,
                changes: change.modifiedFields, // Only changed fields
                version: change.version,
                timestamp: new Date()
            };
            
            await this.apiClient.pushDelta(delta);
            await this.localRepository.markAsSynced(change.id);
        }
    }
}
```

**Python Implementation:**

```python
# infrastructure/sync/delta_sync.py
from typing import Dict, Any, List
from datetime import datetime
from dataclasses import dataclass

@dataclass
class Delta:
    id: str
    entity: str
    changes: Dict[str, Any]
    version: int
    timestamp: datetime

class DeltaSync:
    def __init__(self, api_client, local_repository):
        self.api_client = api_client
        self.local_repository = local_repository
    
    async def pull_deltas(self) -> None:
        last_sync = await self.local_repository.get_last_sync_time()
        
        # Fetch only deltas since last sync
        deltas = await self.api_client.get_deltas(last_sync)
        
        for delta in deltas:
            await self._apply_delta(delta)
        
        await self.local_repository.set_last_sync_time(datetime.now())
    
    async def _apply_delta(self, delta: Delta) -> None:
        existing = await self.local_repository.find_by_id(delta.entity, delta.id)
        
        if not existing:
            # New record, fetch full data
            full = await self.api_client.get_by_id(delta.entity, delta.id)
            await self.local_repository.save(delta.entity, full)
        else:
            # Apply only changed fields
            updated = {**existing, **delta.changes}
            await self.local_repository.update(delta.entity, delta.id, updated)
    
    async def push_deltas(self) -> None:
        pending_changes = await self.local_repository.get_pending_changes()
        
        for change in pending_changes:
            # Send only changed fields
            delta = Delta(
                id=change.id,
                entity=change.entity,
                changes=change.modified_fields,  # Only changed fields
                version=change.version,
                timestamp=datetime.now()
            )
            
            await self.api_client.push_delta(delta)
            await self.local_repository.mark_as_synced(change.id)
```

## Batch Operations

### Strategy: Group Multiple Operations

Reduce network requests by batching operations.

**TypeScript Implementation:**

```typescript
// infrastructure/sync/BatchSync.ts
export class BatchSync {
    private batchSize = 50;
    private batchTimeout = 5000; // 5 seconds
    private pendingBatch: Operation[] = [];
    private batchTimer: NodeJS.Timeout | null = null;
    
    constructor(
        private readonly apiClient: ApiClient,
        private readonly syncQueue: SyncQueue
    ) {}
    
    async queueOperation(operation: Operation): Promise<void> {
        this.pendingBatch.push(operation);
        
        // Flush if batch is full
        if (this.pendingBatch.length >= this.batchSize) {
            await this.flush();
        } else {
            // Schedule flush
            this.scheduleBatchFlush();
        }
    }
    
    private scheduleBatchFlush(): void {
        if (this.batchTimer) {
            clearTimeout(this.batchTimer);
        }
        
        this.batchTimer = setTimeout(() => {
            this.flush();
        }, this.batchTimeout);
    }
    
    async flush(): Promise<void> {
        if (this.pendingBatch.length === 0) return;
        
        if (this.batchTimer) {
            clearTimeout(this.batchTimer);
            this.batchTimer = null;
        }
        
        const batch = [...this.pendingBatch];
        this.pendingBatch = [];
        
        try {
            // Send batch to server
            await this.apiClient.applyBatch(batch);
            
            // Mark all as synced
            for (const operation of batch) {
                await this.syncQueue.markAsSynced(operation.id);
            }
        } catch (error) {
            // Re-queue failed operations
            this.pendingBatch.unshift(...batch);
            throw error;
        }
    }
}
```

## Network-Aware Syncing

### Strategy: Adapt to Network Conditions

**TypeScript Implementation:**

```typescript
// infrastructure/sync/NetworkAwareSync.ts
export class NetworkAwareSync {
    private networkType: NetworkType = 'unknown';
    
    constructor(
        private readonly syncEngine: SyncEngine
    ) {
        this.monitorNetwork();
    }
    
    private monitorNetwork(): void {
        if ('connection' in navigator) {
            const connection = (navigator as any).connection;
            
            this.networkType = this.getNetworkType(connection);
            
            connection.addEventListener('change', () => {
                this.networkType = this.getNetworkType(connection);
                this.adjustSyncStrategy();
            });
        }
        
        // Monitor online/offline
        window.addEventListener('online', () => this.handleOnline());
        window.addEventListener('offline', () => this.handleOffline());
    }
    
    private getNetworkType(connection: any): NetworkType {
        const effectiveType = connection.effectiveType;
        
        if (effectiveType === '4g') return 'fast';
        if (effectiveType === '3g') return 'medium';
        return 'slow';
    }
    
    private adjustSyncStrategy(): void {
        switch (this.networkType) {
            case 'fast':
                // Sync everything, including media
                this.syncEngine.setStrategy({
                    includeMedia: true,
                    batchSize: 100,
                    pollInterval: 10000 // 10 seconds
                });
                break;
                
            case 'medium':
                // Sync data only, smaller batches
                this.syncEngine.setStrategy({
                    includeMedia: false,
                    batchSize: 50,
                    pollInterval: 30000 // 30 seconds
                });
                break;
                
            case 'slow':
                // Minimal sync, critical data only
                this.syncEngine.setStrategy({
                    includeMedia: false,
                    batchSize: 10,
                    pollInterval: 60000, // 60 seconds
                    criticalOnly: true
                });
                break;
        }
    }
    
    private handleOnline(): void {
        console.log('Network available, starting sync');
        this.syncEngine.start();
    }
    
    private handleOffline(): void {
        console.log('Network unavailable, pausing sync');
        this.syncEngine.pause();
    }
}
```

**Dart/Flutter Implementation:**

```dart
// infrastructure/sync/network_aware_sync.dart
import 'package:connectivity_plus/connectivity_plus.dart';

class NetworkAwareSync {
  final SyncEngine _syncEngine;
  final Connectivity _connectivity = Connectivity();
  
  NetworkAwareSync({required SyncEngine syncEngine})
      : _syncEngine = syncEngine {
    _monitorNetwork();
  }
  
  void _monitorNetwork() {
    _connectivity.onConnectivityChanged.listen((result) {
      _adjustSyncStrategy(result);
    });
  }
  
  void _adjustSyncStrategy(ConnectivityResult result) {
    switch (result) {
      case ConnectivityResult.wifi:
        // Fast connection, sync everything
        _syncEngine.setStrategy(SyncStrategy(
          includeMedia: true,
          batchSize: 100,
          pollInterval: Duration(seconds: 10),
        ));
        break;
        
      case ConnectivityResult.mobile:
        // Mobile data, be conservative
        _syncEngine.setStrategy(SyncStrategy(
          includeMedia: false,
          batchSize: 50,
          pollInterval: Duration(seconds: 30),
        ));
        break;
        
      case ConnectivityResult.none:
        // No connection, pause sync
        _syncEngine.pause();
        break;
    }
  }
}
```

## Implementation Examples

### Complete Sync Engine (TypeScript)

```typescript
// infrastructure/sync/SyncEngine.ts
export class SyncEngine {
    private isRunning = false;
    private strategy: SyncStrategy;
    
    constructor(
        private readonly apiClient: ApiClient,
        private readonly localRepository: LocalRepository,
        private readonly syncQueue: SyncQueue,
        private readonly conflictResolver: ConflictResolver
    ) {
        this.strategy = this.getDefaultStrategy();
    }
    
    async start(): Promise<void> {
        if (this.isRunning) return;
        
        this.isRunning = true;
        
        // Initial sync
        await this.performSync();
        
        // Schedule periodic sync
        this.scheduleNextSync();
    }
    
    pause(): void {
        this.isRunning = false;
    }
    
    setStrategy(strategy: Partial<SyncStrategy>): void {
        this.strategy = { ...this.strategy, ...strategy };
    }
    
    private async performSync(): Promise<void> {
        try {
            // Push local changes
            await this.pushChanges();
            
            // Pull remote changes
            await this.pullChanges();
            
            // Resolve conflicts
            await this.resolveConflicts();
            
        } catch (error) {
            console.error('Sync failed:', error);
        }
    }
    
    private async pushChanges(): Promise<void> {
        const operations = await this.syncQueue.getPendingOperations(
            this.strategy.batchSize
        );
        
        if (operations.length === 0) return;
        
        await this.apiClient.applyBatch(operations);
        
        for (const op of operations) {
            await this.syncQueue.markAsSynced(op.id);
        }
    }
    
    private async pullChanges(): Promise<void> {
        const lastSync = await this.localRepository.getLastSyncTime();
        const updates = await this.apiClient.getUpdatesSince(lastSync);
        
        for (const update of updates) {
            await this.localRepository.applyUpdate(update);
        }
        
        await this.localRepository.setLastSyncTime(new Date());
    }
    
    private async resolveConflicts(): Promise<void> {
        const conflicts = await this.conflictResolver.getPendingConflicts();
        
        for (const conflict of conflicts) {
            const resolution = await this.conflictResolver.resolve(conflict);
            await this.localRepository.applyUpdate(resolution);
        }
    }
    
    private scheduleNextSync(): void {
        if (!this.isRunning) return;
        
        setTimeout(() => {
            this.performSync().then(() => this.scheduleNextSync());
        }, this.strategy.pollInterval);
    }
    
    private getDefaultStrategy(): SyncStrategy {
        return {
            includeMedia: true,
            batchSize: 50,
            pollInterval: 30000,
            criticalOnly: false
        };
    }
}
```

## Summary

Sync strategies for offline-first applications:

- **Pull-Based**: Polling, long-polling, webhooks, SSE
- **Push-Based**: Background jobs, service workers
- **Bidirectional**: Combines pull and push
- **Delta Sync**: Only sync changed fields
- **Batch Operations**: Group multiple operations
- **Network-Aware**: Adapt to connection quality

Key takeaways:

1. Choose sync strategy based on requirements (real-time vs eventual consistency)
2. Use delta sync to minimize data transfer
3. Batch operations to reduce network requests
4. Adapt sync behavior to network conditions
5. Handle conflicts gracefully
6. Queue operations for offline resilience
7. Test sync under various network conditions
