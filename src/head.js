import profile from '@data/profile.json'
import projects from '@data/projects.json'

export function pageHead(route) {
  const project = projects.find(p => p.id === route.params.id)
  return project
    ? { title: `${project.title} | ${profile.name}`, description: project.summary }
    : { title: `${profile.name} | ${profile.focus}`, description: profile.intro }
}
