import { writable, derived, get } from 'svelte/store';
import { listen } from '@tauri-apps/api/event';
import { invoke } from '@tauri-apps/api/core';
import type { TrackInfo } from '$types';

interface PlayerState {
  currentTrack: TrackInfo | null;
  isPlaying: boolean;
  position: number;
  duration: number;
  volume: number;
  source: string;
}

function createPlayerStore() {
  const { subscribe, set, update } = writable<PlayerState>({
    currentTrack: null,
    isPlaying: false,
    position: 0,
    duration: 0,
    volume: 1,
    source: 'unknown'
  });

  let unlistenTrack: (() => void) | null = null;
  let unlistenPlayback: (() => void) | null = null;
  let unlistenPosition: (() => void) | null = null;
  let positionInterval: ReturnType<typeof setInterval> | null = null;

  async function start() {
    try {
      // Get initial track
      const track = await invoke<TrackInfo | null>('get_current_track');
      if (track) {
        update(state => ({ ...state, currentTrack: track, isPlaying: track.isPlaying }));
      }

      // Listen for track changes
      unlistenTrack = await listen<TrackInfo | null>('track-changed', (event) => {
        update(state => ({
          ...state,
          currentTrack: event.payload,
          isPlaying: event.payload?.isPlaying ?? false,
          duration: event.payload?.duration ?? 0,
          position: event.payload?.position ?? 0
        }));
      });

      // Listen for playback state changes
      unlistenPlayback = await listen<boolean>('playback-changed', (event) => {
        update(state => ({ ...state, isPlaying: event.payload }));
      });

      // Listen for position updates
      unlistenPosition = await listen<number>('position-changed', (event) => {
        update(state => ({ ...state, position: event.payload }));
      });

      // Fallback: poll position locally for smooth progress bar
      positionInterval = setInterval(() => {
        update(state => {
          if (state.isPlaying && state.duration > 0) {
            const newPos = Math.min(state.position + 500, state.duration);
            return { ...state, position: newPos };
          }
          return state;
        });
      }, 500);

    } catch (e) {
      console.error('Failed to start player listener:', e);
    }
  }

  function stop() {
    unlistenTrack?.();
    unlistenPlayback?.();
    unlistenPosition?.();
    positionInterval && clearInterval(positionInterval);
    unlistenTrack = unlistenPlayback = unlistenPosition = null;
    positionInterval = null;
  }

  async function refreshTrack() {
    try {
      const track = await invoke<TrackInfo | null>('get_current_track');
      if (track) {
        update(state => ({ ...state, currentTrack: track, isPlaying: track.isPlaying }));
      }
    } catch (e) {
      console.error('Failed to refresh track:', e);
    }
  }

  return {
    subscribe,
    start,
    stop,
    refreshTrack,
    getCurrentTrack: () => get({ subscribe } as any).currentTrack,
    getIsPlaying: () => get({ subscribe } as any).isPlaying
  };
}

export const playerStore = createPlayerStore();

// Derived stores for convenience
export const currentTrack = derived(playerStore, $store => $store.currentTrack);
export const isPlaying = derived(playerStore, $store => $store.isPlaying);
export const trackPosition = derived(playerStore, $store => $store.position);
export const trackDuration = derived(playerStore, $store => $store.duration);
export const trackProgress = derived(
  [trackPosition, trackDuration],
  ([$pos, $dur]) => $dur > 0 ? $pos / $dur : 0
);