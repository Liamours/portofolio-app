import { fileURLToPath } from 'node:url'
import vue from '@vitejs/plugin-vue'
import { defineConfig } from 'vite'

const path = folder => fileURLToPath(new URL(`../${folder}`, import.meta.url))

export default defineConfig({
  root: path('.'),
  plugins: [vue()],
  resolve: { alias: { '@': path('src'), '@config': path('config'), '@data': path('data') } },
  server: { port: 4167 },
  preview: { port: 4167 },
})
