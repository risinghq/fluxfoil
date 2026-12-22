import { fileURLToPath } from 'node:url'
import solid from '@solidjs/vite-plugin'
import { defineConfig } from 'vite'

export default defineConfig({
  plugins: [solid()],
  server: {
    // src/example.ts reads the crate's example.
    fs: { allow: [fileURLToPath(new URL('../..', import.meta.url))] },
  },
})
