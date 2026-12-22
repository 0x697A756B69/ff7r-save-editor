import { defineConfig } from 'vitest/config';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import tailwindcss from '@tailwindcss/vite';
import { fileURLToPath } from 'node:url';

const dataDir = fileURLToPath(new URL('../data', import.meta.url));
const dataDirUrl = dataDir.replaceAll('\\', '/');

// The game data JSON files live in ../data; the alias and fs.allow let Vite read them.
const portraitsDir = fileURLToPath(new URL('../portraits', import.meta.url)).replaceAll('\\', '/');

export default defineConfig(({ command }) => ({
  // Browser preview only (dev server): where the user's own portraits are served from. Never in a build.
  define: { __DEV_PORTRAITS__: JSON.stringify(command === 'serve' ? portraitsDir : '') },
  plugins: [tailwindcss(), svelte()],
  resolve: {
    alias: { '@data': dataDir },
    conditions: ['browser'],
  },
  clearScreen: false,
  server: { port: 1420, strictPort: true, fs: { allow: [dataDirUrl, portraitsDir] } },
  build: { target: 'es2022', sourcemap: false },
  test: { environment: 'node', include: ['src/**/*.test.ts'] },
}));
