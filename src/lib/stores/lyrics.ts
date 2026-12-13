import { writable, derived, get } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import type { LyricsData, LyricsLine, TrackInfo } from '$types';
import { currentTrack } from './player';

interface LyricsState {
  data: LyricsData | null;
  currentLineIndex: number;
  loading: boolean;
  error: string | null;
  source: string;
}

function createLyricsStore() {
  const { subscribe, set, update } = writable<LyricsState>({
    data: null,
    currentLineIndex: -1,
    loading: false,
    error: null,
    source: ''
  });

  let lastTrackId: string | null = null;
  let currentLineInterval: ReturnType<typeof setInterval> | null = null;

  function computeCurrentLine(lines: LyricsLine[], position: number): number {
    let index = -1;
    for (let i = 0; i < lines.length; i++) {
      if (lines[i].time <= position) {
        index = i;
      } else {
        break;
      }
    }
    return index;
  }

  function startLineTracking(lines: LyricsLine[], position: number) {
    currentLineInterval?.clearInterval?.();

    update(state => ({
      ...state,
      currentLineIndex: computeCurrentLine(lines, position)
    }));

    currentLineInterval = setInterval(() => {
      const state = get({ subscribe } as any);
      if (state.data) {
        const track = get(currentTrack);
        if (track) {
          const newIndex = computeCurrentLine(state.data.lines, track.position);
          if (newIndex !== state.currentLineIndex) {
            update(s => ({ ...s, currentLineIndex: newIndex }));
          }
        }
      }
    }, 200);
  }

  function stopLineTracking() {
    currentLineInterval?.clearInterval?.();
    currentLineInterval = null;
  }

  async function fetchLyrics(track: TrackInfo) {
    if (!track || (!track.title && !track.artist)) return;

    const trackId = track.trackId || `${track.artist}-${track.title}`.toLowerCase().replace(/\s+/g, '-');

    if (trackId === lastTrackId && get({ subscribe } as any).data) {
      return; // Already have lyrics for this track
    }

    update(state => ({ ...state, loading: true, error: null }));

    try {
      const lyrics = await invoke<LyricsData | null>('fetch_lyrics', {
        track: {
          title: track.title,
          artist: track.artist,
          album: track.album,
          duration: track.duration,
          trackId: track.trackId
        }
      });

      if (lyrics) {
        lastTrackId = trackId;
        update(state => ({
          ...state,
          data: lyrics,
          loading: false,
          source: lyrics.source,
          currentLineIndex: computeCurrentLine(lyrics.lines, track.position)
        }));
        startLineTracking(lyrics.lines, track.position);
      } else {
        update(state => ({
          ...state,
          loading: false,
          error: 'Letra não encontrada',
          data: null
        }));
      }
    } catch (e) {
      console.error('Failed to fetch lyrics:', e);
      update(state => ({
        ...state,
        loading: false,
        error: 'Erro ao buscar letra',
        data: null
      }));
    }
  }

  function clearLyrics() {
    stopLineTracking();
    lastTrackId = null;
    set({
      data: null,
      currentLineIndex: -1,
      loading: false,
      error: null,
      source: ''
    });
  }

  function retry() {
    const track = get(currentTrack);
    if (track) {
      fetchLyrics(track);
    }
  }

  return {
    subscribe,
    fetchLyrics,
    clearLyrics,
    retry,
    stopLineTracking,
    getCurrentLine: () => {
      const state = get({ subscribe } as any);
      if (state.data && state.currentLineIndex >= 0) {
        return state.data.lines[state.currentLineIndex];
      }
      return null;
    },
    getUpcomingLines: (count: number = 5) => {
      const state = get({ subscribe } as any);
      if (!state.data) return [];
      const start = Math.max(0, state.currentLineIndex + 1);
      return state.data.lines.slice(start, start + count);
    },
    getPreviousLines: (count: number = 2) => {
      const state = get({ subscribe } as any);
      if (!state.data) return [];
      const end = Math.max(0, state.currentLineIndex);
      const start = Math.max(0, end - count);
      return state.data.lines.slice(start, end);
    }
  };
}

export const lyricsStore = createLyricsStore();

export const currentLyricsLine = derived(lyricsStore, $store => {
  if ($store.data && $store.currentLineIndex >= 0) {
    return $store.data.lines[$store.currentLineIndex];
  }
  return null;
});

export const upcomingLyricsLines = derived(lyricsStore, $store => {
  if (!$store.data) return [];
  const start = Math.max(0, $store.currentLineIndex + 1);
  return $store.data.lines.slice(start, start + 6);
});

export const previousLyricsLines = derived(lyricsStore, $store => {
  if (!$store.data) return [];
  const end = Math.max(0, $store.currentLineIndex);
  const start = Math.max(0, end - 2);
  return $store.data.lines.slice(start, end);
});

export const lyricsLoading = derived(lyricsStore, $store => $store.loading);
export const lyricsError = derived(lyricsStore, $store => $store.error);
export const hasLyrics = derived(lyricsStore, $store => $store.data !== null);