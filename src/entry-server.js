import { renderToString } from 'vue/server-renderer'
import { createMemoryHistory } from 'vue-router'
import { createApp } from './app.js'
import { pageHead } from './head.js'

export { paths } from './routes.js'

export async function render(url) {
  const { app, router } = createApp(createMemoryHistory())
  await router.push(url)
  return { html: await renderToString(app), head: pageHead(router.currentRoute.value) }
}
