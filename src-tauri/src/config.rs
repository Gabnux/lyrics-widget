use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    pub name: String,
    pub colors: ThemeColors,
    pub fonts: ThemeFonts,
    pub radius: u32,
    pub opacity: f32,
    pub blur: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeColors {
    pub bg: String,
    pub surface: String,
    pub border: String,
    pub text: String,
    pub text_muted: String,
    pub accent: String,
    pub accent_hover: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeFonts {
    pub sans: String,
    pub mono: String,
    pub lyrics: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetConfig {
    pub theme: String,
    pub custom_theme: Option<ThemeConfig>,
    pub position: Position,
    pub size: Size,
    pub always_on_top: bool,
    pub click_through: bool,
    pub show_artwork: bool,
    pub show_artist: bool,
    pub show_progress: bool,
    pub show_translation: bool,
    pub font_size: f32,
    pub line_spacing: f32,
    pub auto_hide: bool,
    pub auto_hide_delay: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

impl Default for ThemeColors {
    fn default() -> Self {
        Self {
            bg: "#1a1a2e".to_string(),
            surface: "#16213e".to_string(),
            border: "#0f3460".to_string(),
            text: "#eaeaea".to_string(),
            text_muted: "#a0a0b0".to_string(),
            accent: "#e94560".to_string(),
            accent_hover: "#ff6b8a".to_string(),
        }
    }
}

impl Default for ThemeFonts {
    fn default() -> Self {
        Self {
            sans: "Inter, system-ui, sans-serif".to_string(),
            mono: "JetBrains Mono, monospace".to_string(),
            lyrics: "Inter, system-ui, sans-serif".to_string(),
        }
    }
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            name: "default".to_string(),
            colors: ThemeColors::default(),
            fonts: ThemeFonts::default(),
            radius: 12,
            opacity: 0.95,
            blur: 20,
        }
    }
}

impl Default for Position {
    fn default() -> Self {
        Self { x: 100.0, y: 100.0 }
    }
}

impl Default for Size {
    fn default() -> Self {
        Self { width: 400.0, height: 300.0 }
    }
}

impl Default for WidgetConfig {
    fn default() -> Self {
        Self {
            theme: "default".to_string(),
            custom_theme: None,
            position: Position::default(),
            size: Size::default(),
            always_on_top: true,
            click_through: false,
            show_artwork: true,
            show_artist: true,
            show_progress: true,
            show_translation: false,
            font_size: 1.0,
            line_spacing: 1.5,
            auto_hide: false,
            auto_hide_delay: 3000,
        }
    }
}

pub fn default_config() -> WidgetConfig {
    WidgetConfig::default()
}

lazy_static::lazy_static! {
    pub static ref BUILTIN_THEMES: HashMap<String, ThemeConfig> = {
        let mut m = HashMap::new();
        m.insert("default".to_string(), ThemeConfig::default());
        m.insert("dracula".to_string(), ThemeConfig {
            name: "dracula".to_string(),
            colors: ThemeColors {
                bg: "#282a36".to_string(),
                surface: "#44475a".to_string(),
                border: "#6272a4".to_string(),
                text: "#f8f8f2".to_string(),
                text_muted: "#6272a4".to_string(),
                accent: "#bd93f9".to_string(),
                accent_hover: "#caa9fa".to_string(),
            },
            ..ThemeConfig::default()
        });
        m.insert("nord".to_string(), ThemeConfig {
            name: "nord".to_string(),
            colors: ThemeColors {
                bg: "#2e3440".to_string(),
                surface: "#3b4252".to_string(),
                border: "#4c566a".to_string(),
                text: "#eceff4".to_string(),
                text_muted: "#81a1c1".to_string(),
                accent: "#88c0d0".to_string(),
                accent_hover: "#8fbcbb".to_string(),
            },
            radius: 8,
            blur: 16,
            ..ThemeConfig::default()
        });
        m.insert("github".to_string(), ThemeConfig {
            name: "github".to_string(),
            colors: ThemeColors {
                bg: "#ffffff".to_string(),
                surface: "#f6f8fa".to_string(),
                border: "#d0d7de".to_string(),
                text: "#24292f".to_string(),
                text_muted: "#656d76".to_string(),
                accent: "#0969da".to_string(),
                accent_hover: "#0860ca".to_string(),
            },
            radius: 8,
            blur: 0,
            ..ThemeConfig::default()
        });
        m.insert("oled".to_string(), ThemeConfig {
            name: "oled".to_string(),
            colors: ThemeColors {
                bg: "#000000".to_string(),
                surface: "#111111".to_string(),
                border: "#222222".to_string(),
                text: "#ffffff".to_string(),
                text_muted: "#888888".to_string(),
                accent: "#00ff88".to_string(),
                accent_hover: "#33ff99".to_string(),
            },
            radius: 16,
            opacity: 1.0,
            blur: 0,
            ..ThemeConfig::default()
        });
        m.insert("rose".to_string(), ThemeConfig {
            name: "rose".to_string(),
            colors: ThemeColors {
                bg: "#fff1f3".to_string(),
                surface: "#ffe4e6".to_string(),
                border: "#fda4af".to_string(),
                text: "#9f1239".to_string(),
                text_muted: "#be123c".to_string(),
                accent: "#e11d48".to_string(),
                accent_hover: "#be123c".to_string(),
            },
            radius: 16,
            blur: 20,
            ..ThemeConfig::default()
        });
        m.insert("ocean".to_string(), ThemeConfig {
            name: "Ocean".to_string(),
            colors: ThemeColors {
                bg: "#001f3f".to_string(),
                surface: "#003366".to_string(),
                border: "#0074d9".to_string(),
                text: "#ffffff".to_string(),
                text_muted: "#7fdbff".to_string(),
                accent: "#39cccc".to_string(),
                accent_hover: "#7fdbff".to_string(),
            },
            fonts: ThemeFonts {
                sans: "Inter".to_string(),
                mono: "JetBrains Mono".to_string(),
                lyrics: "Inter".to_string(),
            },
            radius: 12,
            opacity: 0.95,
            blur: 20,
        });
        m
    };
}
