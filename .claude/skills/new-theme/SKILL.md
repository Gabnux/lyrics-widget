---
name: new-theme
description: Generate a new theme template for config.rs
disable-model-invocation: true
---

# New Theme Generator

Creates a new theme entry for `src-tauri/src/config.rs` with all required fields.

## Usage

```
/new-theme "Meu Tema" --colors "#1a1a2e,#16213e,#0f3460,#eaeaea,#a0a0b0,#e94560,#ff6b8a" --fonts "Inter,JetBrains Mono,Inter" --radius 12 --opacity 0.95 --blur 20
```

Or interactively:
```
/new-theme
```

## Arguments

| Arg | Required | Description |
|-----|----------|-------------|
| `name` | Yes | Theme display name |
| `--colors` | No | 7 hex colors: bg,surface,border,text,text-muted,accent,accent-hover |
| `--fonts` | No | 3 fonts: sans,mono,lyrics |
| `--radius` | No | Border radius (0-24) |
| `--opacity` | No | Window opacity (0.3-1.0) |
| `--blur` | No | Backdrop blur (0-40) |

## Script

```bash
#!/bin/bash

# Parse args
NAME=""
COLORS=""
FONTS=""
RADIUS=12
OPACITY=0.95
BLUR=20

for arg in "$@"; do
  case $arg in
    --colors=*) COLORS="${arg#*=}" ;;
    --fonts=*) FONTS="${arg#*=}" ;;
    --radius=*) RADIUS="${arg#*=}" ;;
    --opacity=*) OPACITY="${arg#*=}" ;;
    --blur=*) BLUR="${arg#*=}" ;;
    *) [[ -z "$NAME" ]] && NAME="$arg" ;;
  esac
done

if [[ -z "$NAME" ]]; then
  echo "Usage: /new-theme \"Nome do Tema\" [--colors=\"#hex,...\"] [--fonts=\"font1,font2,font3\"] [--radius=N] [--opacity=N] [--blur=N]"
  exit 1
fi

# Generate key (lowercase, no spaces)
KEY=$(echo "$NAME" | tr '[:upper:]' '[:lower:]' | sed 's/ /-/g' | sed 's/[^a-z0-9-]//g')

# Default colors (Dracula-like)
if [[ -z "$COLORS" ]]; then
  COLORS="#282a36,#44475a,#6272a4,#f8f8f2,#6272a4,#bd93f9,#caa9fa"
fi
IFS=',' read -r BG SURFACE BORDER TEXT TEXT_MUTED ACCENT ACCENT_HOVER <<< "$COLORS"

# Default fonts
if [[ -z "$FONTS" ]]; then
  FONTS="Inter,JetBrains Mono,Inter"
fi
IFS=',' read -r FONT_SANS FONT_MONO FONT_LYRICS <<< "$FONTS"

CONFIG_FILE="src-tauri/src/config.rs"

# Generate theme entry
cat <<EOF

    ("$KEY".to_string(), ThemeConfig {
        name: "$NAME".to_string(),
        colors: ThemeColors {
            bg: "$BG".to_string(),
            surface: "$SURFACE".to_string(),
            border: "$BORDER".to_string(),
            text: "$TEXT".to_string(),
            text_muted: "$TEXT_MUTED".to_string(),
            accent: "$ACCENT".to_string(),
            accent_hover: "$ACCENT_HOVER".to_string(),
        },
        fonts: ThemeFonts {
            sans: "$FONT_SANS".to_string(),
            mono: "$FONT_MONO".to_string(),
            lyrics: "$FONT_LYRICS".to_string(),
        },
        radius: $RADIUS,
        opacity: $OPACITY,
        blur: $BLUR,
    }),
EOF

echo ""
echo "✅ Theme '$NAME' (key: '$KEY') generated above."
echo "📝 Add it to BUILTIN_THEMES in $CONFIG_FILE"
echo "🔧 Then rebuild: /tauri-build"
```