import { writable, get } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { WebviewWindow } from '@tauri-apps/api/webviewWindow';
import type { WidgetConfig } from '$types';

interface WindowState {
  isVisible: boolean;
  isSettingsOpen: boolean;
  isDragging: boolean;
  position: { x: number; y: number };
  size: { width: number; height: number };
}

function createWindowStore() {
  const { subscribe, set, update } = writable<WindowState>({
    isVisible: false,
    isSettingsOpen: false,
    isDragging: false,
    position: { x: 100, y: 100 },
    size: { width: 400, height: 300 }
  });

  let widgetWindow: WebviewWindow | null = null;
  let settingsWindow: WebviewWindow | null = null;

  async function init() {
    try {
      widgetWindow = getCurrentWindow();
      const config = await invoke<WidgetConfig>('get_config');

      if (config) {
        update(state => ({
          ...state,
          position: config.position,
          size: config.size
        }));
      }

      // Listen for window drag events
      widgetWindow.onDragDropEvent?.(event => {
        if (event.payload.type === 'enter') {
          update(state => ({ ...state, isDragging: true }));
        } else if (event.payload.type === 'leave' || event.payload.type === 'drop') {
          update(state => ({ ...state, isDragging: false }));
        }
      });

      // Listen for position/size changes
      widgetWindow.onMoved?.(({ payload }) => {
        update(state => ({ ...state, position: payload }));
        invoke('update_window_position', { position: payload });
      });

      widgetWindow.onResized?.(({ payload }) => {
        update(state => ({ ...state, size: { width: payload.width, height: payload.height } }));
        invoke('update_window_size', { size: { width: payload.width, height: payload.height } });
      });

    } catch (e) {
      console.error('Failed to init window store:', e);
    }
  }

  async function show() {
    if (widgetWindow) {
      await widgetWindow.show();
      await widgetWindow.setFocus();
      update(state => ({ ...state, isVisible: true }));
    }
  }

  async function hide() {
    if (widgetWindow) {
      await widgetWindow.hide();
      update(state => ({ ...state, isVisible: false }));
    }
  }

  async function toggle() {
    const state = get({ subscribe } as any);
    if (state.isVisible) {
      await hide();
    } else {
      await show();
    }
  }

  async function openSettings() {
    if (!settingsWindow) {
      settingsWindow = new WebviewWindow('settings', {
        url: '/settings',
        title: 'Lyrics Widget - Settings',
        width: 520,
        height: 600,
        minWidth: 480,
        minHeight: 500,
        resizable: true,
        decorations: true,
        center: true
      });

      settingsWindow.once('tauri://created', () => {
        update(state => ({ ...state, isSettingsOpen: true }));
      });

      settingsWindow.onCloseRequested?.(() => {
        update(state => ({ ...state, isSettingsOpen: false }));
        settingsWindow = null;
      });
    } else {
      await settingsWindow.show();
      await settingsWindow.setFocus();
      update(state => ({ ...state, isSettingsOpen: true }));
    }
  }

  async function closeSettings() {
    if (settingsWindow) {
      await settingsWindow.close();
      settingsWindow = null;
      update(state => ({ ...state, isSettingsOpen: false }));
    }
  }

  async function setClickThrough(enabled: boolean) {
    if (widgetWindow) {
      await widgetWindow.setIgnoreCursorEvents(enabled);
      await invoke('set_click_through', { enabled });
    }
  }

  async function setAlwaysOnTop(enabled: boolean) {
    if (widgetWindow) {
      await widgetWindow.setAlwaysOnTop(enabled);
      await invoke('set_always_on_top', { enabled });
    }
  }

  async function updateOpacity(opacity: number) {
    if (widgetWindow) {
      await invoke('set_window_opacity', { opacity });
    }
  }

  function setDragging(dragging: boolean) {
    update(state => ({ ...state, isDragging: dragging }));
  }

  return {
    subscribe,
    init,
    show,
    hide,
    toggle,
    openSettings,
    closeSettings,
    setClickThrough,
    setAlwaysOnTop,
    updateOpacity,
    setDragging
  };
}

export const windowStore = createWindowStore();