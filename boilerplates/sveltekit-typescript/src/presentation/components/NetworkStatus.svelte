<script lang="ts">
  import { isOnline, pendingSyncCount, triggerSync } from '../../application/state/syncStore';

  async function handleSyncClick() {
    await triggerSync();
  }
</script>

<div class="network-status">
  <div class="status-indicator" class:online={$isOnline} class:offline={!$isOnline}>
    <span class="dot"></span>
    <span class="text">{$isOnline ? 'Online' : 'Offline'}</span>
  </div>

  {#if $pendingSyncCount > 0}
    <button class="sync-button" on:click={handleSyncClick} disabled={!$isOnline}>
      Sync ({$pendingSyncCount})
    </button>
  {/if}
</div>

<style>
  .network-status {
    display: flex;
    align-items: center;
    gap: 1rem;
  }

  .status-indicator {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.5rem 1rem;
    border-radius: 20px;
    background-color: rgba(255, 255, 255, 0.2);
  }

  .dot {
    width: 0.5rem;
    height: 0.5rem;
    border-radius: 50%;
    animation: pulse 2s infinite;
  }

  .status-indicator.online .dot {
    background-color: #4ade80;
  }

  .status-indicator.offline .dot {
    background-color: #f87171;
  }

  .text {
    font-size: 0.875rem;
    font-weight: 500;
  }

  .sync-button {
    padding: 0.5rem 1rem;
    background-color: rgba(255, 255, 255, 0.9);
    color: var(--color-primary);
    border: none;
    border-radius: 4px;
    font-size: 0.875rem;
    font-weight: 500;
    cursor: pointer;
    transition: all 0.2s;
  }

  .sync-button:hover:not(:disabled) {
    background-color: white;
    transform: translateY(-1px);
  }

  .sync-button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  @keyframes pulse {
    0%,
    100% {
      opacity: 1;
    }
    50% {
      opacity: 0.5;
    }
  }
</style>
