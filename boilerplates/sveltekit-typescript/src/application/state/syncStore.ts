import { writable } from 'svelte/store';
import { syncEngine } from '../../infrastructure/sync/SyncEngine';
import { NetworkMonitor } from '../../infrastructure/sync/NetworkMonitor';

// Network status store
export const isOnline = writable(true);

// Sync status store
export const pendingSyncCount = writable(0);

// Network monitor instance
const networkMonitor = new NetworkMonitor();

/**
 * Initialize sync monitoring
 */
export function initializeSyncMonitoring(): void {
  // Update online status
  isOnline.set(networkMonitor.isOnline());

  // Listen for network changes
  networkMonitor.onOnline(() => {
    isOnline.set(true);
  });

  networkMonitor.onOffline(() => {
    isOnline.set(false);
  });

  // Update pending sync count periodically
  updatePendingSyncCount();
  setInterval(updatePendingSyncCount, 5000);
}

/**
 * Update pending sync count
 */
async function updatePendingSyncCount(): Promise<void> {
  const count = await syncEngine.getPendingCount();
  pendingSyncCount.set(count);
}

/**
 * Manually trigger sync
 */
export async function triggerSync(): Promise<void> {
  await syncEngine.sync();
  await updatePendingSyncCount();
}
