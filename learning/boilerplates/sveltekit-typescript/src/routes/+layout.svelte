<script lang="ts">
  import { onMount } from 'svelte';
  import { initializeSyncMonitoring } from '../application/state/syncStore';
  import NetworkStatus from '../presentation/components/NetworkStatus.svelte';
  import '../presentation/styles/global.css';

  onMount(() => {
    initializeSyncMonitoring();
  });
</script>

<div class="app">
  <header>
    <h1>Offline-First Task Manager</h1>
    <NetworkStatus />
  </header>

  <main>
    <slot />
  </main>

  <footer>
    <p>Built with SvelteKit + Dexie.js</p>
  </footer>
</div>

<style>
  .app {
    display: flex;
    flex-direction: column;
    min-height: 100vh;
  }

  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 1rem 2rem;
    background-color: var(--color-primary);
    color: white;
  }

  header h1 {
    margin: 0;
    font-size: 1.5rem;
  }

  main {
    flex: 1;
    padding: 2rem;
    max-width: 1200px;
    width: 100%;
    margin: 0 auto;
  }

  footer {
    padding: 1rem;
    text-align: center;
    background-color: var(--color-bg-secondary);
    color: var(--color-text-secondary);
  }

  footer p {
    margin: 0;
  }
</style>
