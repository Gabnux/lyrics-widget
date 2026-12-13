<script lang="ts">
  import { onMount } from 'svelte';
  import { themeStore } from '$stores';
  import { windowStore } from '$stores';
  import { invoke } from '@tauri-apps/api/core';
  import { X, Palette, Monitor, MousePointer, Eye, Save, RotateCcw } from 'lucide-svelte';
  import { getContrastColor } from '$utils';
  import type { ThemeConfig } from '$stores';

  let activeTab = 'appearance';
  let config = themeStore.getCurrentConfig();
  let customTheme = config.customTheme ? { ...config.customTheme } : null;
  let editingCustom = false;

  const tabs = [
    { id: 'appearance', label: 'Aparência', icon: Palette },
    { id: 'behavior', label: 'Comportamento', icon: Monitor },
    { id: 'display', label: 'Exibição', icon: Eye },
    { id: 'advanced', label: 'Avançado', icon: MousePointer }
  ];

  const builtinThemes = themeStore.getBuiltinThemes();
  let currentThemeName = themeStore.getCurrentConfig().theme;

  // Reactive updates
  $: config = themeStore.getCurrentConfig();
  $: currentThemeName = themeStore.getCurrentConfig().theme;
  $: customTheme = config.customTheme ? { ...config.customTheme } : null;

  function selectTheme(name: string) {
    themeStore.setTheme(name);
    editingCustom = false;
  }

  function startCustomTheme() {
    const current = themeStore.getCurrentTheme();
    editingCustom = true;
    customTheme = { ...current, name: 'custom' };
  }

  function updateCustomColor(key: string, value: string) {
    if (customTheme) {
      const typedKey = key as keyof ThemeConfig['colors'];
      customTheme.colors[typedKey] = value;
      themeStore.updateCustomTheme({ colors: customTheme.colors });
    }
  }

  function updateCustomFont(key: string, value: string) {
    if (customTheme) {
      const typedKey = key as keyof ThemeConfig['fonts'];
      customTheme.fonts[typedKey] = value;
      themeStore.updateCustomTheme({ fonts: customTheme.fonts });
    }
  }

  function updateCustomNumber(key: 'radius' | 'opacity' | 'blur', value: number) {
    if (customTheme) {
      (<Record<string, number>>customTheme)[key] = value;
      themeStore.updateCustomTheme({ [key]: value });
    }
  }

  function resetToDefault() {
    themeStore.setTheme('default');
    editingCustom = false;
    customTheme = null;
  }

  async function exportConfig() {
    try {
      const config = themeStore.getCurrentConfig();
      const blob = new Blob([JSON.stringify(config, null, 2)], { type: 'application/json' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = 'lyrics-widget-config.json';
      a.click();
      URL.revokeObjectURL(url);
    } catch (e) {
      console.error('Failed to export config:', e);
    }
  }

  async function importConfig(event: Event) {
    const input = event.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;

    try {
      const text = await file.text();
      const config = JSON.parse(text);
      await themeStore.saveConfig(config);
      themeStore.loadConfig();
    } catch (e) {
      console.error('Failed to import config:', e);
      alert('Arquivo de configuração inválido');
    }
    input.value = '';
  }

  async function closeSettings() {
    windowStore.closeSettings();
  }
</script>

<div class="settings-window">
  <!-- Header -->
  <header class="settings-header no-drag">
    <h1 class="settings-title">Configurações</h1>
    <div class="header-actions">
      <button class="icon-btn" on:click={exportConfig} title="Exportar configuração">
        <Save class="w-5 h-5" />
      </button>
      <label class="icon-btn" title="Importar configuração">
        <RotateCcw class="w-5 h-5" />
        <input type="file" accept=".json" on:change={importConfig} class="hidden" />
      </label>
      <button class="icon-btn close-btn" on:click={closeSettings} title="Fechar">
        <X class="w-5 h-5" />
      </button>
    </div>
  </header>

  <!-- Tabs -->
  <nav class="settings-tabs" role="tablist">
    {#each tabs as tab}
      <button
        role="tab"
        class="tab-btn"
        class:active={activeTab === tab.id}
        on:click={() => activeTab = tab.id}
        aria-selected={activeTab === tab.id}
      >
        <tab.icon class="w-5 h-5" />
        <span>{tab.label}</span>
      </button>
    {/each}
  </nav>

  <!-- Tab Panels -->
  <main class="settings-content">
    <!-- Appearance Tab -->
    {#if activeTab === 'appearance'}
      <div class="tab-panel" role="tabpanel">
        <section class="settings-section">
          <h2>Temas Prontos</h2>
          <div class="theme-grid">
            {#each builtinThemes as theme}
              <button
                class="theme-card"
                class:active={currentThemeName === theme.name && !editingCustom}
                on:click={() => selectTheme(theme.name)}
                style="--theme-bg: {theme.colors.bg}; --theme-surface: {theme.colors.surface}; --theme-accent: {theme.colors.accent}; --theme-text: {theme.colors.text};"
              >
                <div class="theme-preview">
                  <div class="preview-bar" style="background: var(--theme-surface)"></div>
                  <div class="preview-text" style="color: var(--theme-text)">Letra da música</div>
                  <div class="preview-accent" style="background: var(--theme-accent)"></div>
                </div>
                <span class="theme-name">{theme.name}</span>
              </button>
            {/each}

            {#if editingCustom}
              <button class="theme-card custom active" on:click={() => editingCustom = true}>
                <div class="theme-preview">
                  <div class="preview-bar" style="background: {customTheme?.colors.surface}"></div>
                  <div class="preview-text" style="color: {customTheme?.colors.text}">Tema Personalizado</div>
                  <div class="preview-accent" style="background: {customTheme?.colors.accent}"></div>
                </div>
                <span class="theme-name">Personalizado ✏️</span>
              </button>
            {:else}
              <button class="theme-card custom" on:click={startCustomTheme}>
                <div class="theme-preview add-theme">
                  <span class="plus">+</span>
                </div>
                <span class="theme-name">Novo Tema</span>
              </button>
            {/if}
          </div>
        </section>

        {#if editingCustom && customTheme}
          <section class="settings-section">
            <h2>Personalizar Tema</h2>
            <div class="custom-theme-editor">
              <div class="editor-row">
                <label>Nome do tema</label>
                <input
                  type="text"
                  bind:value={customTheme.name}
                  on:input={() => themeStore.updateCustomTheme({ name: customTheme.name })}
                  placeholder="Meu Tema"
                />
              </div>

              <div class="editor-group">
                <h3>Cores</h3>
                <div class="color-grid">
                  {#each Object.entries(customTheme.colors) as [key, value]}
                    <div class="color-input">
                      <label>{key}</label>
                      <div class="color-picker-wrapper">
                        <input
                          type="color"
                          value={value}
                          on:input={(e) => updateCustomColor(key, e.target.value)}
                        />
                        <span class="color-hex">{value}</span>
                      </div>
                    </div>
                  {/each}
                </div>
              </div>

              <div class="editor-group">
                <h3>Fontes</h3>
                <div class="font-grid">
                  {#each Object.entries(customTheme.fonts) as [key, value]}
                    <div class="font-input">
                      <label>{key}</label>
                      <input
                        type="text"
                        value={value}
                        on:input={(e) => updateCustomFont(key, e.target.value)}
                        placeholder="Fonte"
                      />
                    </div>
                  {/each}
                </div>
              </div>

              <div class="editor-group">
                <h3>Outros</h3>
                <div class="slider-grid">
                  <div class="slider-input">
                    <label>Borda arredondada: {customTheme.radius}px</label>
                    <input
                      type="range"
                      min="0"
                      max="24"
                      bind:value={customTheme.radius}
                      on:input={() => updateCustomNumber('radius', customTheme.radius)}
                    />
                  </div>
                  <div class="slider-input">
                    <label>Opacidade: {Math.round(customTheme.opacity * 100)}%</label>
                    <input
                      type="range"
                      min="0.3"
                      max="1"
                      step="0.05"
                      bind:value={customTheme.opacity}
                      on:input={() => updateCustomNumber('opacity', customTheme.opacity)}
                    />
                  </div>
                  <div class="slider-input">
                    <label>Blur: {customTheme.blur}px</label>
                    <input
                      type="range"
                      min="0"
                      max="40"
                      bind:value={customTheme.blur}
                      on:input={() => updateCustomNumber('blur', customTheme.blur)}
                    />
                  </div>
                </div>
              </div>

              <div class="editor-actions">
                <button class="btn-secondary" on:click={resetToDefault}>
                  Restaurar Padrão
                </button>
              </div>
            </div>
          </section>
        {/if}
      </div>
    {/if}

    <!-- Behavior Tab -->
    {#if activeTab === 'behavior'}
      <div class="tab-panel" role="tabpanel">
        <section class="settings-section">
          <h2>Janela</h2>
          <div class="setting-row">
            <label class="setting-label">
              <span>Sempre no topo</span>
              <input
                type="checkbox"
                bind:value={config.alwaysOnTop}
                on:change={(e) => themeStore.saveConfig({ alwaysOnTop: e.target.checked })}
              />
            </label>
          </div>
          <div class="setting-row">
            <label class="setting-label">
              <span>Click-through (clicar através do widget)</span>
              <input
                type="checkbox"
                bind:value={config.clickThrough}
                on:change={(e) => themeStore.saveConfig({ clickThrough: e.target.checked })}
              />
            </label>
          </div>
          <div class="setting-row">
            <label class="setting-label">
              <span>Ocultar automaticamente</span>
              <input
                type="checkbox"
                bind:value={config.autoHide}
                on:change={(e) => themeStore.saveConfig({ autoHide: e.target.checked })}
              />
            </label>
          </div>
          {#if $themeStore.getCurrentConfig().autoHide}
            <div class="setting-row">
              <label class="setting-label">
                <span>Atraso para ocultar (ms)</span>
                <input
                  type="number"
                  min="500"
                  max="30000"
                  step="500"
                  bind:value={config.autoHideDelay}
                  on:change={(e) => themeStore.saveConfig({ autoHideDelay: Number(e.target.value) })}
                />
              </label>
            </div>
          {/if}
        </section>
      </div>
    {/if}

    <!-- Display Tab -->
    {#if activeTab === 'display'}
      <div class="tab-panel" role="tabpanel">
        <section class="settings-section">
          <h2>Elementos Visíveis</h2>
          <div class="setting-row">
            <label class="setting-label">
              <span>Mostrar capa do álbum</span>
              <input
                type="checkbox"
                bind:value={config.showArtwork}
                on:change={(e) => themeStore.saveConfig({ showArtwork: e.target.checked })}
              />
            </label>
          </div>
          <div class="setting-row">
            <label class="setting-label">
              <span>Mostrar artista</span>
              <input
                type="checkbox"
                bind:value={config.showArtist}
                on:change={(e) => themeStore.saveConfig({ showArtist: e.target.checked })}
              />
            </label>
          </div>
          <div class="setting-row">
            <label class="setting-label">
              <span>Mostrar barra de progresso</span>
              <input
                type="checkbox"
                bind:value={config.showProgress}
                on:change={(e) => themeStore.saveConfig({ showProgress: e.target.checked })}
              />
            </label>
          </div>
          <div class="setting-row">
            <label class="setting-label">
              <span>Mostrar tradução (quando disponível)</span>
              <input
                type="checkbox"
                bind:value={config.showTranslation}
                on:change={(e) => themeStore.saveConfig({ showTranslation: e.target.checked })}
              />
            </label>
          </div>
        </section>

        <section class="settings-section">
          <h2>Tipografia</h2>
          <div class="setting-row">
            <label class="setting-label">
              <span>Tamanho da fonte: {$themeStore.getCurrentConfig().fontSize}x</span>
              <input
                type="range"
                min="0.7"
                max="1.5"
                step="0.05"
                bind:value={config.fontSize}
                on:change={(e) => themeStore.saveConfig({ fontSize: Number(e.target.value) })}
              />
            </label>
          </div>
          <div class="setting-row">
            <label class="setting-label">
              <span>Espaçamento entre linhas: {$themeStore.getCurrentConfig().lineSpacing}</span>
              <input
                type="range"
                min="1"
                max="2.5"
                step="0.1"
                bind:value={config.lineSpacing}
                on:change={(e) => themeStore.saveConfig({ lineSpacing: Number(e.target.value) })}
              />
            </label>
          </div>
        </section>
      </div>
    {/if}

    <!-- Advanced Tab -->
    {#if activeTab === 'advanced'}
      <div class="tab-panel" role="tabpanel">
        <section class="settings-section">
          <h2>Desenvolvedor</h2>
          <div class="setting-row">
            <button class="btn-secondary" on:click={() => invoke('open_devtools')}>
              Abrir DevTools
            </button>
          </div>
          <div class="setting-row">
            <button class="btn-secondary" on:click={() => invoke('clear_cache')}>
              Limpar Cache de Letras
            </button>
          </div>
          <div class="setting-row">
            <button class="btn-danger" on:click={() => invoke('reset_all_settings')}>
              Resetar Todas as Configurações
            </button>
          </div>
        </section>

        <section class="settings-section">
          <h2>Sobre</h2>
          <p class="text-widget-text-muted text-sm">
            Lyrics Widget v0.1.0<br />
            Feito com Tauri + Svelte + Rust
          </p>
        </section>
      </div>
    {/if}
  </main>
</div>

<style>
  .settings-window {
    display: flex;
    flex-direction: column;
    height: 100%;
    background-color: var(--widget-bg);
    color: var(--widget-text);
    font-family: var(--font-sans);
  }

  .settings-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 1rem;
    border-bottom: 1px solid var(--widget-border);
  }
  .settings-title {
    font-size: 1.125rem;
    font-weight: 600;
  }
  .header-actions {
    display: flex;
    align-items: center;
    gap: 0.25rem;
  }
  .icon-btn {
    padding: 0.5rem;
    border-radius: 0.5rem;
    color: var(--widget-text-muted);
    transition: color 150ms, background-color 150ms;
    position: relative;
  }
  .icon-btn:hover {
    color: var(--widget-text);
    background-color: var(--widget-surface);
  }
  .close-btn:hover {
    color: var(--widget-accent);
    background-color: color-mix(in srgb, var(--widget-accent) 10%, transparent);
  }

  .settings-tabs {
    display: flex;
    gap: 0.25rem;
    padding: 0 1rem 0.75rem;
    border-bottom: 1px solid var(--widget-border);
    overflow-x: auto;
  }
  .tab-btn {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.5rem 1rem;
    border-radius: 0.5rem;
    color: var(--widget-text-muted);
    white-space: nowrap;
  }
  .tab-btn:hover {
    color: var(--widget-text);
    background-color: var(--widget-surface);
    transition: color 150ms, background-color 150ms;
  }
  .tab-btn.active {
    color: var(--widget-accent);
    background-color: color-mix(in srgb, var(--widget-accent) 10%, transparent);
    font-weight: 500;
  }

  .settings-content {
    flex: 1;
    overflow-y: auto;
    padding: 1rem;
    display: flex;
    flex-direction: column;
    gap: 1.5rem;
  }

  .tab-panel {
    animation: fadeIn 0.2s ease-out;
  }
  @keyframes fadeIn {
    from { opacity: 0; transform: translateY(4px); }
    to { opacity: 1; transform: translateY(0); }
  }

  .settings-section {
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }
  .settings-section h2 {
    font-size: 0.875rem;
    font-weight: 600;
    color: var(--widget-text-muted);
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .theme-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 0.75rem;
  }
  @media (min-width: 640px) {
    .theme-grid {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
  }
  @media (min-width: 1024px) {
    .theme-grid {
      grid-template-columns: repeat(4, minmax(0, 1fr));
    }
  }
  .theme-card {
    position: relative;
    padding: 0.75rem;
    border-radius: 0.75rem;
    border: 2px solid var(--widget-border);
    background-color: var(--widget-surface);
    transition: all 200ms;
  }
  .theme-card:hover {
    border-color: color-mix(in srgb, var(--widget-accent) 50%, transparent);
  }
  .theme-card.active {
    border-color: var(--widget-accent);
  }
  .theme-card.custom {
    background-color: color-mix(in srgb, var(--widget-surface) 50%, transparent);
  }
  .theme-preview.add-theme {
    border-style: dashed;
    border-color: color-mix(in srgb, var(--widget-border) 50%, transparent);
  }
  .theme-preview.add-theme:hover {
    border-color: color-mix(in srgb, var(--widget-accent) 50%, transparent);
    background-color: color-mix(in srgb, var(--widget-accent) 5%, transparent);
  }
  .theme-preview {
    height: 5rem;
    border-radius: 0.5rem;
    overflow: hidden;
    margin-bottom: 0.5rem;
    position: relative;
    background: var(--theme-bg);
  }
  .theme-preview.add-theme {
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .preview-bar {
    height: 0.75rem;
    width: 100%;
  }
  .preview-text {
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    font-size: 0.875rem;
    font-weight: 500;
  }
  .preview-accent {
    position: absolute;
    bottom: 0;
    left: 0;
    right: 0;
    height: 0.25rem;
  }
  .plus {
    font-size: 1.875rem;
    color: color-mix(in srgb, var(--widget-text-muted) 50%, transparent);
  }
  .theme-name {
    font-size: 0.75rem;
    color: var(--widget-text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    display: block;
  }
  .theme-card.active .theme-name {
    color: var(--widget-accent);
    font-weight: 500;
  }

  .custom-theme-editor {
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }
  .editor-row {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }
  .editor-row label {
    min-width: 100px;
    font-size: 0.875rem;
    color: var(--widget-text-muted);
  }
  .editor-row input {
    flex: 1;
    padding: 0.5rem 0.75rem;
    border-radius: 0.5rem;
    background-color: var(--widget-bg);
    border: 1px solid var(--widget-border);
    color: var(--widget-text);
  }
  .editor-row input:focus {
    border-color: var(--widget-accent);
    outline: none;
  }

  .editor-group {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }
  .editor-group h3 {
    font-size: 0.875rem;
    font-weight: 500;
    color: var(--widget-text);
  }

  .color-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 0.75rem;
  }
  @media (min-width: 640px) {
    .color-grid {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
  }
  .color-input {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }
  .color-input label {
    font-size: 0.75rem;
    color: var(--widget-text-muted);
  }
  .color-picker-wrapper {
    position: relative;
  }
  .color-picker-wrapper input[type="color"] {
    width: 2.5rem;
    height: 2.5rem;
    border-radius: 0.5rem;
    border: 1px solid var(--widget-border);
    cursor: pointer;
    appearance: none;
    background: none;
  }
  .color-picker-wrapper input[type="color"]::-webkit-color-swatch-wrapper {
    padding: 0;
  }
  .color-picker-wrapper input[type="color"]::-webkit-color-swatch {
    border-radius: 0.5rem;
    border: 1px solid var(--widget-border);
  }
  .color-hex {
    position: absolute;
    right: 0;
    top: 100%;
    margin-top: 0.25rem;
    font-size: 0.75rem;
    color: var(--widget-text-muted);
    background-color: var(--widget-bg);
    padding: 0.125rem 0.5rem;
    border-radius: 0.25rem;
    white-space: nowrap;
  }

  .font-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 0.75rem;
  }
  .font-input {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }
  .font-input label {
    font-size: 0.75rem;
    color: var(--widget-text-muted);
  }
  .font-input input {
    padding: 0.5rem 0.75rem;
    border-radius: 0.5rem;
    background-color: var(--widget-bg);
    border: 1px solid var(--widget-border);
    font-size: 0.875rem;
    color: var(--widget-text);
  }
  .font-input input:focus {
    border-color: var(--widget-accent);
    outline: none;
  }

  .slider-grid {
    display: grid;
    gap: 0.75rem;
  }
  .slider-input label {
    display: block;
    font-size: 0.875rem;
    color: var(--widget-text-muted);
    margin-bottom: 0.25rem;
  }
  .slider-input input[type="range"] {
    width: 100%;
    accent-color: var(--widget-accent);
  }

  .editor-actions {
    display: flex;
    justify-content: flex-end;
    padding-top: 1rem;
    border-top: 1px solid var(--widget-border);
  }

  .setting-row {
    padding-top: 0.5rem;
    padding-bottom: 0.5rem;
  }
  .setting-label {
    display: flex;
    align-items: center;
    justify-content: space-between;
    cursor: pointer;
  }
  .setting-label input[type="checkbox"] {
    width: 1.25rem;
    height: 1.25rem;
    accent-color: var(--widget-accent);
    border-radius: 0.25rem;
    border: 1px solid var(--widget-border);
    background-color: var(--widget-bg);
  }
  .setting-label input[type="checkbox"]:checked {
    background-color: var(--widget-accent);
  }
  .setting-label input[type="number"] {
    width: 6rem;
    padding: 0.25rem 0.5rem;
    border-radius: 0.5rem;
    background-color: var(--widget-bg);
    border: 1px solid var(--widget-border);
    text-align: right;
    font-size: 0.875rem;
    color: var(--widget-text);
  }
  .setting-label input[type="number"]:focus {
    border-color: var(--widget-accent);
    outline: none;
  }

  .btn-secondary {
    padding: 0.5rem 1rem;
    border-radius: 0.5rem;
    background-color: var(--widget-surface);
    color: var(--widget-text);
    transition: background-color 150ms;
    font-size: 0.875rem;
  }
  .btn-secondary:hover {
    background-color: var(--widget-border);
  }
  .btn-danger {
    padding: 0.5rem 1rem;
    border-radius: 0.5rem;
    background-color: color-mix(in srgb, #ef4444 20%, transparent);
    color: #f87171;
    transition: background-color 150ms;
    font-size: 0.875rem;
  }
  .btn-danger:hover {
    background-color: color-mix(in srgb, #ef4444 30%, transparent);
  }

  @media (prefers-reduced-motion: reduce) {
    * {
      animation-duration: 0.01ms !important;
      transition-duration: 0.01ms !important;
    }
  }
</style>