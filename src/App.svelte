<script lang="ts">
  import { onMount } from 'svelte';
  import { Widget, Settings } from '$components';
  import { windowStore } from '$stores';
  import { themeStore } from '$stores';
  import { invoke } from '@tauri-apps/api/core';

  let currentView = 'widget';

  onMount(() => {
    // Determine which window we're in
    const path = window.location.pathname;
    if (path === '/settings') {
      currentView = 'settings';
    }

    // Listen for window events
    window.addEventListener('tauri://drag-drop', () => {
      windowStore.setDragging(true);
    });
  });

  // Reactive: update currentView based on URL
  $: {
    if (typeof window !== 'undefined') {
      currentView = window.location.pathname === '/settings' ? 'settings' : 'widget';
    }
  }
</script>

<svelte:head>
  <title>{currentView === 'settings' ? 'Configurações' : 'Lyrics Widget'}</title>
</svelte:head>

<div class="app" class:settings={currentView === 'settings'}>
  {#if currentView === 'widget'}
    <Widget />
  {:else}
    <Settings />
  {/if}
</div>

<style>
  .app {
    @apply w-full h-full;
  }
  .app.settings {
    background-color: var(--widget-bg);
  }
</style>