/**
 * Network monitor for detecting online/offline status
 */
export class NetworkMonitor {
  private onlineCallbacks: Array<() => void> = [];
  private offlineCallbacks: Array<() => void> = [];

  constructor() {
    if (typeof window !== 'undefined') {
      window.addEventListener('online', () => this.handleOnline());
      window.addEventListener('offline', () => this.handleOffline());
    }
  }

  /**
   * Check if currently online
   */
  isOnline(): boolean {
    if (typeof navigator === 'undefined') {
      return true; // Assume online during SSR
    }
    return navigator.onLine;
  }

  /**
   * Register callback for online event
   */
  onOnline(callback: () => void): void {
    this.onlineCallbacks.push(callback);
  }

  /**
   * Register callback for offline event
   */
  onOffline(callback: () => void): void {
    this.offlineCallbacks.push(callback);
  }

  /**
   * Handle online event
   */
  private handleOnline(): void {
    console.log('Network status: online');
    this.onlineCallbacks.forEach((callback) => callback());
  }

  /**
   * Handle offline event
   */
  private handleOffline(): void {
    console.log('Network status: offline');
    this.offlineCallbacks.forEach((callback) => callback());
  }
}
