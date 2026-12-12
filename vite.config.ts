import { svelte } from '@sveltejs/vite-plugin-svelte';
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';
import { dumpsPlugin } from './scripts/dumps/plugin.ts';

export default defineConfig({
  plugins: [svelte(), dumpsPlugin(fileURLToPath(new URL('./mock_dumps', import.meta.url)))],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ['**/src-tauri/**', '**/mock_dumps/**'] },
  },
});
