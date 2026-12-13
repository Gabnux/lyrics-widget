export interface TrackInfo {
  title: string;
  artist: string;
  album?: string;
  artworkUrl?: string;
  duration: number; // milliseconds
  position: number; // milliseconds
  isPlaying: boolean;
  source: 'spotify' | 'apple' | 'mpris' | 'unknown';
  trackId?: string; // Spotify ID, etc.
}

export interface LyricsLine {
  time: number; // milliseconds
  text: string;
  translation?: string;
}

export interface LyricsData {
  trackId: string;
  title: string;
  artist: string;
  synced: boolean;
  lines: LyricsLine[];
  source: 'lrclib' | 'genius' | 'musixmatch' | 'local' | 'fallback';
  fetchedAt: number;
}

export interface ThemeConfig {
  name: string;
  colors: {
    bg: string;
    surface: string;
    border: string;
    text: string;
    textMuted: string;
    accent: string;
    accentHover: string;
  };
  fonts: {
    sans: string;
    mono: string;
    lyrics: string;
  };
  radius: number;
  opacity: number; // 0-1
  blur: number; // backdrop blur px
}

export interface WidgetConfig {
  theme: string; // theme name or 'custom'
  customTheme?: ThemeConfig;
  position: { x: number; y: number };
  size: { width: number; height: number };
  alwaysOnTop: boolean;
  clickThrough: boolean;
  showArtwork: boolean;
  showArtist: boolean;
  showProgress: boolean;
  showTranslation: boolean;
  fontSize: number; // base font size multiplier
  lineSpacing: number;
  autoHide: boolean;
  autoHideDelay: number; // ms
}

export interface LyricsProvider {
  name: string;
  search(track: TrackInfo): Promise<LyricsData | null>;
  getSyncedLyrics?(track: TrackInfo): Promise<LyricsData | null>;
}

export interface PlayerBackend {
  name: string;
  getCurrentTrack(): Promise<TrackInfo | null>;
  onTrackChange(callback: (track: TrackInfo | null) => void): () => void;
  onPlaybackChange(callback: (playing: boolean) => void): () => void;
}

export type WindowLabel = 'widget' | 'settings';

export interface TauriApi {
  invoke: (cmd: string, args?: Record<string, unknown>) => Promise<unknown>;
  listen: (event: string, handler: (e: { payload: unknown }) => void) => Promise<() => void>;
  emit: (event: string, payload: unknown) => Promise<void>;
}