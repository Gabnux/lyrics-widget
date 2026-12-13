import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import tailwindcss from '@tailwindcss/vite';
import path from 'path';

export default defineConfig({
  plugins: [svelte({ configFile: './svelte.config.js' }), tailwindcss({ sources: ['src/**/*.{svelte,css,js,ts,html}'] })],
  resolve: {
    alias: {
      $lib: path.resolve('./src/lib'),
      $components: path.resolve('./src/lib/components'),
      $stores: path.resolve('./src/lib/stores'),
      $types: path.resolve('./src/lib/types'),
      $utils: path.resolve('./src/lib/utils'),
      $app: path.resolve('./src/app')
    }
  },
  build: {
    target: 'es2022',
    minify: 'esbuild'
  },
  server: {
    port: 1420,
    strictPort: true
  },
  optimizeDeps: {
    exclude: ['src-tauri/target/doc']
  }
});