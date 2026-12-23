import { createApp as createClientApp, createSSRApp } from 'vue'
import { createRouter } from 'vue-router'
import App from './App.vue'
import { routes, scrollBehavior } from './routes.js'
import './styles/base.css'
import './styles/shared.css'

export function createApp(history) {
  // The development server sends an empty page, so there is no HTML to reuse.
  const app = import.meta.env.DEV ? createClientApp(App) : createSSRApp(App)
  const router = createRouter({ history, routes, scrollBehavior })
  app.use(router)
  return { app, router }
}
