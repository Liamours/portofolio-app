import projects from '@data/projects.json'
import HomePage from './pages/HomePage.vue'
import ProjectPage from './pages/ProjectPage.vue'

export const routes = [
  { path: '/', name: 'home', component: HomePage },
  { path: '/projects/:id/', name: 'project', component: ProjectPage, props: true },
]

export const paths = ['/', ...projects.map(p => `/projects/${p.id}/`)]

export function scrollBehavior(to, from, saved) {
  if (saved) return saved
  const behavior = to.path === from.path ? 'smooth' : 'instant'
  return to.hash ? { el: to.hash, behavior } : { top: 0, behavior }
}
