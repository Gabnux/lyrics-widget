# Lyrics Widget

Um widget desktop flutuante totalmente personalizável que mostra a letra da música tocando no Spotify (e outros players MPRIS).

## Características

- 🎵 **Detecção automática** do Spotify via MPRIS (Linux), Media Session (Windows), NowPlaying (macOS)
- 📝 **Letras sincronizadas** (LRC) via LRCLIB + fallback para Genius/Musixmatch
- 🎨 **Totalmente personalizável**: temas, cores, fontes, posição, tamanho, opacidade, blur
- 📌 **Sempre no topo**, janela frameless, arrastável, redimensionável
- 🖱️ **Click-through** opcional (clicar através do widget)
- ⌨️ **System tray** com menu rápido
- 💾 **Persistência** de configuração e posição
- 🔄 **Hot-reload** no desenvolvimento

## Stack

- **Frontend**: Svelte 4 + Tailwind CSS 4 (via @tailwindcss/vite) + Vite
- **Backend**: Rust + Tauri 2
- **APIs de letras**: LRCLIB (principal), Genius, Musixmatch (fallback)

## Pré-requisitos

- Node.js 18+
- Rust 1.75+
- Tauri CLI 2 (`cargo install tauri-cli@2`)
- Dependências do sistema para Tauri (ver [docs](https://tauri.app/v2/guides/getting-started/prerequisites))

### Linux
```bash
# Ubuntu/Debian
sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libdbus-1-dev

# Arch / CachyOS
sudo pacman -S webkit2gtk-4.1 libayatana-appindicator librsvg dbus
```

### Instalação via Pacman (Arch/CachyOS)
```bash
# Baixe o pacote .pkg.tar.zst e instale
sudo pacman -U lyrics-widget-bin-0.1.0-1-x86_64.pkg.tar.zst
```

## Instalação e Desenvolvimento

```bash
# 1. Clone/entre na pasta
cd lyrics-widget

# 2. Instale dependências frontend
npm install

# 3. Rode em modo desenvolvimento
npm run tauri:dev
```

## Build para Produção

```bash
npm run tauri:build
```

O binário final estará em `src-tauri/target/release/bundle/`.

## Configuração

### APIs de Letras (Opcional)

Para melhores resultados, configure chaves de API:

```bash
# Genius API (para letras não-sincronizadas)
export GENIUS_API_TOKEN="seu_token_genius"

# Musixmatch API
export MUSIXMATCH_API_KEY="sua_chave_musixmatch"
```

### Temas

O widget vem com 6 temas prontos:
- **default** - Roxo escuro
- **dracula** - Dracula theme
- **nord** - Nord theme
- **github** - Light theme
- **oled** - True black
- **rose** - Rosa claro

Ou crie o seu próprio no painel de configurações (botão direito no widget → Settings).

## Atalhos

- **Clique direito** no widget → Abre configurações
- **Duplo clique** → Mostra/esconde widget
- **Arrastar** → Move o widget
- **Redimensionar** → Bordas/ cantos

## Estrutura do Projeto

```
lyrics-widget/
├── src/                    # Frontend Svelte
│   ├── lib/
│   │   ├── components/     # Widget.svelte, Settings.svelte
│   │   ├── stores/         # theme, player, lyrics, window
│   │   ├── types/          # TypeScript interfaces
│   │   └── utils/          # Helpers (formatTime, parseLRC, etc)
│   ├── App.svelte          # Roteamento widget/settings
│   ├── main.ts             # Entry point
│   └── app.css             # Tailwind CSS 4 (@theme) + CSS variables
├── src-tauri/              # Backend Rust
│   ├── src/
│   │   ├── main.rs         # Entry point + commands
│   │   ├── player/         # MPRIS/Windows/macOS detection
│   │   ├── lyrics/         # LRCLIB, Genius, Musixmatch providers
│   │   ├── config.rs       # Temas e configuração
│   │   └── window_utils.rs # Platform-specific window tweaks
│   ├── Cargo.toml
│   └── tauri.conf.json
├── package.json
├── vite.config.ts
├── svelte.config.js
├── tsconfig.json
└── README.md
```

> **Nota**: Tailwind CSS 4 usa a diretiva `@theme` no `app.css` — não há `tailwind.config.js` nem `postcss.config.js`.

## Personalização Avançada

### Adicionar Nova Fonte de Letras

1. Crie um novo provider em `src-tauri/src/lyrics/mod.rs` implementando `LyricsProvider`
2. Adicione ao `MultiProvider::new()`

### Temas Programáticos

```rust
// Em config.rs, adicione ao BUILTIN_THEMES
ThemeConfig {
    name: "meu-tema".to_string(),
    colors: ThemeColors { ... },
    fonts: ThemeFonts { ... },
    radius: 12,
    opacity: 0.95,
    blur: 20,
}
```

### CSS Customizado

As variáveis CSS são aplicadas automaticamente:
```css
:root {
  --widget-bg: #1a1a2e;
  --widget-surface: #16213e;
  --widget-border: #0f3460;
  --widget-text: #eaeaea;
  --widget-text-muted: #a0a0b0;
  --widget-accent: #e94560;
  --widget-accent-hover: #ff6b8a;
  --font-sans: Inter, system-ui, sans-serif;
  --font-mono: JetBrains Mono, monospace;
  --font-lyrics: Inter, system-ui, sans-serif;
  --widget-radius: 12px;
  --widget-opacity: 0.95;
  --widget-blur: 20px;
}
```

## Troubleshooting

### Widget não aparece
- Verifique se o Spotify está tocando
- No Linux: `dbus-monitor` para ver eventos MPRIS
- No Windows: Verifique "Global System Media Transport Controls" nas configurações

### Letras não sincronizam
- LRCLIB pode não ter a música - fallback usa Genius (não sincronizado)
- Adicione a música no [lrclib.net](https://lrclib.net)

### Performance
- O widget usa ~15-30MB RAM
- Cache de letras em memória (limpa ao fechar)

## Licença

MIT - Sinta-se livre para modificar e distribuir.