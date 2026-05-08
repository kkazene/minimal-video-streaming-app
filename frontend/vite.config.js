import { defineConfig } from 'vite'
import { svelte } from '@sveltejs/vite-plugin-svelte'

export default defineConfig({
  plugins: [svelte()],
  server: {
    port: 3000,
    host: '0.0.0.0',
    proxy: {
      '/upload': 'http://127.0.0.1:8000',
      '/stream': 'http://127.0.0.1:8000',
      '/status': 'http://127.0.0.1:8000'
    }
  }
})
