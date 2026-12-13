import { writable, derived, get } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { ThemeConfig, WidgetConfig } from '$types';

const DEFAULT_THEME: ThemeConfig = {
  name: 'default',
  colors: {
    bg: '#1a1a2e',
    surface: '#16213e',
    border: '#0f3460',
    text: '#eaeaea',
    textMuted: '#a0a0b0',
    accent: '#e94560',
    accentHover: '#ff6b8a'
  },
  fonts: {
    sans: 'Inter, system-ui, sans-serif',
    mono: 'JetBrains Mono, monospace',
    lyrics: 'Inter, system-ui, sans-serif'
  },
  radius: 12,
  opacity: 0.95,
  blur: 20
};

const BUILTIN_THEMES: Record<string, ThemeConfig> = {
  default: DEFAULT_THEME,
  dracula: {
    name: 'dracula',
    colors: {
      bg: '#282a36',
      surface: '#44475a',
      border: '#6272a4',
      text: '#f8f8f2',
      textMuted: '#6272a4',
      accent: '#bd93f9',
      accentHover: '#caa9fa'
    },
    fonts: DEFAULT_THEME.fonts,
    radius: 12,
    opacity: 0.95,
    blur: 20
  },
  nord: {
    name: 'nord',
    colors: {
      bg: '#2e3440',
      surface: '#3b4252',
      border: '#4c566a',
      text: '#eceff4',
      textMuted: '#81a1c1',
      accent: '#88c0d0',
      accentHover: '#8fbcbb'
    },
    fonts: DEFAULT_THEME.fonts,
    radius: 8,
    opacity: 0.95,
    blur: 16
  },
  github: {
    name: 'github',
    colors: {
      bg: '#ffffff',
      surface: '#f6f8fa',
      border: '#d0d7de',
      text: '#24292f',
      textMuted: '#656d76',
      accent: '#0969da',
      accentHover: '#0860ca'
    },
    fonts: DEFAULT_THEME.fonts,
    radius: 8,
    opacity: 0.95,
    blur: 0
  },
  oled: {
    name: 'oled',
    colors: {
      bg: '#000000',
      surface: '#111111',
      border: '#222222',
      text: '#ffffff',
      textMuted: '#888888',
      accent: '#00ff88',
      accentHover: '#33ff99'
    },
    fonts: DEFAULT_THEME.fonts,
    radius: 16,
    opacity: 1,
    blur: 0
  },
  rose: {
    name: 'rose',
    colors: {
      bg: '#fff1f3',
      surface: '#ffe4e6',
      border: '#fda4af',
      text: '#9f1239',
      textMuted: '#be123c',
      accent: '#e11d48',
      accentHover: '#be123c'
    },
    fonts: DEFAULT_THEME.fonts,
    radius: 16,
    opacity: 0.95,
    blur: 20
  }
};

const DEFAULT_CONFIG: WidgetConfig = {
  theme: 'default',
  position: { x: 100, y: 100 },
  size: { width: 400, height: 300 },
  alwaysOnTop: true,
  clickThrough: false,
  showArtwork: true,
  showArtist: true,
  showProgress: true,
  showTranslation: false,
  fontSize: 1,
  lineSpacing: 1.5,
  autoHide: false,
  autoHideDelay: 3000
};

function createThemeStore() {
  const { subscribe, set, update } = writable<ThemeConfig>(DEFAULT_THEME);
  const { subscribe: configSubscribe, set: configSet, update: configUpdate } = writable<WidgetConfig>(DEFAULT_CONFIG);

  function applyTheme(theme: ThemeConfig) {
    const root = document.documentElement;
    Object.entries(theme.colors).forEach(([key, value]) => {
      root.style.setProperty(`--widget-${key}`, value);
    });
    Object.entries(theme.fonts).forEach(([key, value]) => {
      root.style.setProperty(`--font-${key}`, value);
    });
    root.style.setProperty('--widget-radius', `${theme.radius}px`);
    root.style.setProperty('--widget-opacity', theme.opacity.toString());
    root.style.setProperty('--widget-blur', `${theme.blur}px`);
  }

  function loadBuiltinTheme(name: string) {
    const theme = BUILTIN_THEMES[name];
    if (theme) {
      set(theme);
      applyTheme(theme);
      return theme;
    }
    return null;
  }

  async function loadConfig() {
    try {
      const saved = await invoke<WidgetConfig>('get_config');
      if (saved) {
        configSet(saved);
        if (saved.customTheme) {
          set(saved.customTheme);
          applyTheme(saved.customTheme);
        } else {
          loadBuiltinTheme(saved.theme);
        }
      }
    } catch (e) {
      console.warn('Failed to load config:', e);
      loadBuiltinTheme('default');
    }
    // Listen for config reload from tray
    setupConfigReloadListener();
  }

  function setupConfigReloadListener() {
    listen<WidgetConfig>('config-reloaded', (event) => {
      const config = event.payload;
      configSet(config);
      if (config.customTheme) {
        set(config.customTheme);
        applyTheme(config.customTheme);
      } else {
        loadBuiltinTheme(config.theme);
      }
    }).catch(console.error);
  }

  async function saveConfig(config: Partial<WidgetConfig>) {
    const current = get({ subscribe: configSubscribe } as any);
    const merged = { ...current, ...config };
    configSet(merged);
    await invoke('save_config', { config: merged });
  }

  function setTheme(name: string, custom?: ThemeConfig) {
    if (custom) {
      set(custom);
      applyTheme(custom);
      saveConfig({ theme: 'custom', customTheme: custom });
    } else {
      const theme = loadBuiltinTheme(name);
      if (theme) {
        saveConfig({ theme: name, customTheme: undefined });
      }
    }
  }

  function updateCustomTheme(updates: Partial<ThemeConfig>) {
    update(current => {
      const merged = { ...current, ...updates };
      applyTheme(merged);
      saveConfig({ customTheme: merged });
      return merged;
    });
  }

  return {
    subscribe,
    configSubscribe,
    loadConfig,
    saveConfig,
    setTheme,
    updateCustomTheme,
    loadBuiltinTheme,
    getBuiltinThemes: () => Object.values(BUILTIN_THEMES),
    getCurrentTheme: () => get({ subscribe } as any),
    getCurrentConfig: () => get({ subscribe: configSubscribe } as any)
  };
}

export const themeStore = createThemeStore();