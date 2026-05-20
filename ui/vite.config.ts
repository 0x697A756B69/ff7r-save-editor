import { defineConfig } from 'vitest/config';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import tailwindcss from '@tailwindcss/vite';
import { fileURLToPath } from 'node:url';

const dataDir = fileURLToPath(new URL('../data', import.meta.url));

// The game data JSON files live in ../data; the alias and fs.allow let Vite read them.
export default defineConfig({
  plugins: [tailwindcss(), svelte()],
  resolve: {
    alias: { '@data': dataDir },
    conditions: ['browser'],
  },
  clearScreen: false,
  server: { port: 1420, strictPort: true, fs: { allow: ['..'] } },
  build: { target: 'es2022', sourcemap: false },
  test: { environment: 'node', include: ['src/**/*.test.ts'] },
});
