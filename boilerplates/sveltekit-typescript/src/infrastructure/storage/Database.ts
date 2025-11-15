import Dexie, { type EntityTable } from 'dexie';

/**
 * Task data structure for IndexedDB
 */
export interface TaskData {
  id: string;
  title: string;
  description: string;
  status: 'pending' | 'completed';
  createdAt: string;
  updatedAt: string;
  syncedAt: string | null;
}

/**
 * Sync queue item for offline operations
 */
export interface SyncQueueItem {
  id?: number;
  operation: 'create' | 'update' | 'delete';
  entityType: 'task';
  entityId: string;
  data: Record<string, unknown> | null;
  timestamp: string;
  retryCount: number;
}

/**
 * Database class using Dexie for IndexedDB access
 */
export class AppDatabase extends Dexie {
  tasks!: EntityTable<TaskData, 'id'>;
  syncQueue!: EntityTable<SyncQueueItem, 'id'>;

  constructor() {
    super('OfflineFirstApp');

    this.version(1).stores({
      tasks: 'id, status, createdAt, updatedAt, syncedAt',
      syncQueue: '++id, timestamp, entityType, entityId'
    });
  }
}

// Export singleton instance
export const db = new AppDatabase();
