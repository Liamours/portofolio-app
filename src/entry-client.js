import { createWebHistory } from 'vue-router'
import { createApp } from './app.js'
import { pageHead } from './head.js'

const { app, router } = createApp(createWebHistory())
router.afterEach(to => { document.title = pageHead(to).title })
router.isReady().then(() => app.mount('#app'))
