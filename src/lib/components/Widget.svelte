<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import {
    currentTrack,
    isPlaying,
    trackPosition,
    trackDuration,
    trackProgress
  } from '$stores';
  import {
    lyricsStore,
    currentLyricsLine,
    upcomingLyricsLines,
    previousLyricsLines,
    lyricsLoading,
    lyricsError,
    hasLyrics
  } from '$stores';
  import { windowStore } from '$stores';
  import { themeStore } from '$stores';
  import { formatTime } from '$utils';
  import { Music, Pause, Play, Settings, X, Maximize2, Minimize2 } from 'lucide-svelte';

  let widgetContainer: HTMLDivElement;
  let isHovered = false;
  let dragStartX = 0;
  let dragStartY = 0;
  let windowStartX = 0;
  let windowStartY = 0;

  const playerUnsub = currentTrack.subscribe(track => {
    if (track) {
      lyricsStore.fetchLyrics(track);
    } else {
      lyricsStore.clearLyrics();
    }
  });

  const playingUnsub = isPlaying.subscribe(playing => {
    // Could trigger animations here
  });

  onMount(() => {
    windowStore.init();
    playerStore.start();
    themeStore.loadConfig();
  });

  onDestroy(() => {
    playerUnsub();
    playingUnsub();
    playerStore.stop();
    lyricsStore.stopLineTracking();
  });

  function handleMouseDown(event: MouseEvent) {
    if ((event.target as HTMLElement).closest('.no-drag')) return;
    if (event.button !== 0) return;

    isHovered = true;
    dragStartX = event.screenX;
    dragStartY = event.screenY;

    windowStore.setDragging(true);
    invoke('start_drag').catch(console.error);
  }

  function handleMouseUp() {
    windowStore.setDragging(false);
  }

  function handleMouseLeave() {
    isHovered = false;
  }

  function handleContextMenu(event: MouseEvent) {
    event.preventDefault();
    windowStore.openSettings();
  }

  function handleDoubleClick() {
    windowStore.toggle();
  }

  async function togglePlayPause() {
    await invoke('toggle_play_pause');
  }

  async function openSettings() {
    windowStore.openSettings();
  }

  async function closeWidget() {
    windowStore.hide();
  }

  async function minimizeWidget() {
    await invoke('minimize_widget');
  }
</script>

<div
  class="widget-container drag-handle"
  bind:this={widgetContainer}
  on:mousedown={handleMouseDown}
  on:mouseup={handleMouseUp}
  on:mouseleave={handleMouseLeave}
  on:contextmenu={handleContextMenu}
  on:dblclick={handleDoubleClick}
  role="region"
  aria-label="Lyrics Widget"
>
  <!-- Window Controls (show on hover) -->
  <div class="window-controls no-drag" class:visible={isHovered}>
    <button
      class="control-btn"
      on:click={minimizeWidget}
      aria-label="Minimize"
      title="Minimize"
    >
      <Minimize2 class="w-4 h-4" />
    </button>
    <button
      class="control-btn"
      on:click={openSettings}
      aria-label="Settings"
      title="Settings"
    >
      <Settings class="w-4 h-4" />
    </button>
    <button
      class="control-btn close-btn"
      on:click={closeWidget}
      aria-label="Close"
      title="Hide Widget"
    >
      <X class="w-4 h-4" />
    </button>
  </div>

  {#if !$hasLyrics && !$lyricsLoading && !$lyricsError}
    <!-- No track playing state -->
    <div class="empty-state">
      <Music class="w-12 h-12 text-widget-text-muted mx-auto mb-4" />
      <p class="text-widget-text-muted text-center">
        {#if $currentTrack}
          Nenhuma letra encontrada para<br />
          <span class="text-widget-text font-medium">{"{$currentTrack.title}"}</span>
          <br />
          <span class="text-widget-text-muted">por {$currentTrack.artist}</span>
        {:else}
          Nenhuma música tocando<br />
          <span class="text-widget-text-muted text-sm">Abra o Spotify e toque algo</span>
        {/if}
      </p>
      {#if $lyricsError}
        <button
          class="mt-4 px-4 py-2 text-sm bg-widget-accent text-white rounded-lg hover:bg-widget-accent-hover transition-colors"
          on:click={() => lyricsStore.retry()}
        >
          Tentar novamente
        </button>
      {/if}
    </div>
  {:else}
    <!-- Lyrics Display -->
    <div class="lyrics-display">
      {#if $currentTrack && ($themeStore.getCurrentConfig().showArtwork || $themeStore.getCurrentConfig().showArtist)}
        <div class="track-info">
          {#if $themeStore.getCurrentConfig().showArtwork && $currentTrack.artworkUrl}
            <img
              class="artwork"
              src="{$currentTrack.artworkUrl}"
              alt=""
              loading="lazy"
            />
          {/if}
          <div class="track-meta">
            {#if $themeStore.getCurrentConfig().showArtist}
              <p class="track-title">{$currentTrack.title}</p>
              <p class="track-artist">{$currentTrack.artist}</p>
            {/if}
            {#if $themeStore.getCurrentConfig().showProgress && $trackDuration > 0}
              <div class="progress-bar-container">
                <div
                  class="progress-bar-fill"
                  style="width: {$trackProgress * 100}%"
                ></div>
              </div>
              <div class="progress-time">
                <span>{formatTime($trackPosition)}</span>
                <span>{formatTime($trackDuration)}</span>
              </div>
            {/if}
          </div>
        </div>
      {/if}

      {#if $lyricsLoading}
        <div class="loading-state">
          <div class="spinner"></div>
          <p class="text-widget-text-muted">Buscando letra...</p>
        </div>
      {:else if $lyricsError}
        <div class="error-state">
          <p class="text-widget-text-muted">{$lyricsError}</p>
          <button
            class="mt-3 px-4 py-2 text-sm bg-widget-accent text-white rounded-lg hover:bg-widget-accent-hover transition-colors"
            on:click={() => lyricsStore.retry()}
          >
            Tentar novamente
          </button>
        </div>
      {:else if $hasLyrics}
        <div class="lyrics-content">
          {#each $previousLyricsLines as line, i}
            <p class="lyrics-line previous" style="--delay: {i * 50}ms">
              {line.text}
            </p>
          {/each}

          {#if $currentLyricsLine}
            <p class="lyrics-line current animate-pulse-soft">
              {$currentLyricsLine.text}
            </p>
          {/if}

          {#each $upcomingLyricsLines as line, i}
            <p class="lyrics-line upcoming" style="--delay: {i * 50}ms">
              {line.text}
            </p>
          {/each}

          {#if !$currentLyricsLine && !$upcomingLyricsLines.length && !$previousLyricsLines.length}
            <p class="lyrics-line text-widget-text-muted text-center">
              Letra sem sincronização temporal
            </p>
          {/if}
        </div>
      {/if}
    </div>
  {/if}

  <!-- Play/Pause indicator -->
  {#if $currentTrack}
    <div class="play-indicator no-drag" class:playing={$isPlaying}>
      {#if $isPlaying}
        <Pause class="w-5 h-5" />
      {:else}
        <Play class="w-5 h-5" />
      {/if}
    </div>
  {/if}
</div>

<style>
  .widget-container {
    position: relative;
    width: 100%;
    height: 100%;
    min-height: 120px;
    border-radius: var(--widget-radius);
    background-color: color-mix(in srgb, var(--widget-bg) var(--widget-opacity), transparent);
    backdrop-filter: blur(var(--widget-blur));
    border: 1px solid var(--widget-border);
    overflow: hidden;
    transition: all 200ms;
    box-shadow: var(--widget-shadow);
    font-family: var(--font-lyrics);
  }

  .window-controls {
    position: absolute;
    top: 0.5rem;
    right: 0.5rem;
    display: flex;
    gap: 0.25rem;
    opacity: 0;
    pointer-events: none;
    transition: opacity 150ms;
  }
  .window-controls.visible {
    opacity: 1;
    pointer-events: auto;
  }
  .control-btn {
    padding: 0.375rem;
    border-radius: 0.5rem;
    transition: color 150ms;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--widget-text-muted);
    background-color: color-mix(in srgb, var(--widget-surface) 50%, transparent);
  }
  .control-btn:hover {
    background-color: var(--widget-border);
    color: var(--widget-text);
  }
  .close-btn:hover {
    background-color: color-mix(in srgb, var(--widget-accent) 20%, transparent);
    color: var(--widget-accent);
  }

  .empty-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    height: 100%;
    padding: 1.5rem;
    text-align: center;
  }

  .track-info {
    display: flex;
    align-items: flex-start;
    gap: 0.75rem;
    padding: 1rem;
    border-bottom: 1px solid var(--widget-border);
  }
  .artwork {
    width: 4rem;
    height: 4rem;
    border-radius: 0.5rem;
    object-fit: cover;
    box-shadow: 0 10px 15px -3px rgba(0, 0, 0, 0.1), 0 4px 6px -2px rgba(0, 0, 0, 0.05);
    flex-shrink: 0;
  }
  .track-meta {
    flex: 1;
    min-width: 0;
  }
  .track-title {
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    font-size: 1rem;
    color: var(--widget-text);
  }
  .track-artist {
    font-size: 0.875rem;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    margin-top: 0.125rem;
    color: var(--widget-text-muted);
  }
  .progress-bar-container {
    margin-top: 0.5rem;
    height: 0.25rem;
    border-radius: 9999px;
    overflow: hidden;
    background-color: var(--widget-border);
  }
  .progress-bar-fill {
    height: 100%;
    transition: all 500ms ease-out;
    background-color: var(--widget-accent);
  }
  .progress-time {
    display: flex;
    justify-content: space-between;
    font-size: 0.75rem;
    margin-top: 0.25rem;
    color: var(--widget-text-muted);
    font-family: var(--font-mono);
  }

  .lyrics-display {
    flex: 1;
    overflow: hidden;
  }

  .loading-state,
  .error-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    height: 100%;
    padding: 1.5rem;
    text-align: center;
    gap: 0.75rem;
  }
  .spinner {
    width: 2rem;
    height: 2rem;
    border: 2px solid var(--widget-border);
    border-top-color: var(--widget-accent);
    border-radius: 9999px;
    animation: spin 1s linear infinite;
  }

  .lyrics-content {
    height: 100%;
    overflow-y: auto;
    padding: 1rem;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    scrollbar-width: thin;
    scrollbar-color: var(--widget-border) transparent;
  }
  .lyrics-line {
    transition: all 300ms ease-out;
    opacity: 0;
    animation: slideUp 0.3s ease-out forwards;
    animation-delay: var(--delay, 0ms);
  }
  .lyrics-line.previous {
    font-size: 0.875rem;
    line-height: var(--line-spacing, 1.5);
    color: var(--widget-text-muted);
  }
  .lyrics-line.current {
    font-weight: 600;
    font-size: 1.125rem;
    line-height: var(--line-spacing, 1.5);
    position: relative;
    color: var(--widget-accent);
  }
  .lyrics-line.current::before {
    content: '';
    position: absolute;
    left: -1.5rem;
    top: 50%;
    transform: translateY(-50%);
    width: 0.5rem;
    height: 0.5rem;
    border-radius: 9999px;
    background-color: var(--widget-accent);
  }
  .lyrics-line.upcoming {
    font-size: 0.875rem;
    line-height: var(--line-spacing, 1.5);
    color: color-mix(in srgb, var(--widget-text-muted) 60%, transparent);
  }

  .play-indicator {
    position: absolute;
    bottom: 0.5rem;
    right: 0.5rem;
    width: 2.5rem;
    height: 2.5rem;
    border-radius: 9999px;
    display: flex;
    align-items: center;
    justify-content: center;
    background-color: color-mix(in srgb, var(--widget-accent) 20%, transparent);
    color: var(--widget-accent);
    opacity: 0;
    transition: opacity 200ms;
  }
  .play-indicator.playing {
    opacity: 1;
    animation: pulseSoft 2s ease-in-out infinite;
  }

  @media (prefers-reduced-motion: reduce) {
    * {
      animation-duration: 0.01ms !important;
      transition-duration: 0.01ms !important;
    }
  }

  @keyframes spin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
  }
  @keyframes slideUp {
    from { opacity: 0; transform: translateY(10px); }
    to { opacity: 1; transform: translateY(0); }
  }
  @keyframes pulseSoft {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.5; }
  }
</style>