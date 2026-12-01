<template>
  <div>
    <NavBar />

    <main v-if="project" class="detail container">
      <NuxtLink to="/#projects" class="btn btn--ghost back">Back to all projects</NuxtLink>

      <p class="label">{{ meta }}</p>
      <h1>{{ project.title }}</h1>
      <p v-if="project.institution" class="note">{{ project.institution }}</p>
      <p v-if="project.funding" class="note">{{ project.funding }}</p>

      <p class="summary">{{ project.summary }}</p>
      <p v-if="project.narrative" class="narrative">{{ project.narrative }}</p>

      <div v-if="project.images?.length" class="images">
        <img v-for="img in project.images" :key="img" :src="img" :alt="project.title" loading="lazy" />
      </div>

      <ul v-if="project.stats?.length" class="stats">
        <li v-for="s in project.stats" :key="s.label">
          <strong>{{ s.value }}</strong>
          <span>{{ s.label }}</span>
        </li>
      </ul>

      <h2>What I did</h2>
      <ul class="highlights">
        <li v-for="(h, i) in project.highlights" :key="i">{{ h }}</li>
      </ul>

      <h2>Technology</h2>
      <ul class="stack">
        <li v-for="s in project.stack" :key="s">{{ s }}</li>
      </ul>

      <p class="links">
        <a v-if="project.links?.github" :href="project.links.github" target="_blank" rel="noopener noreferrer" class="btn">Open the GitHub repository</a>
        <a v-if="project.links?.demo" :href="project.links.demo" target="_blank" rel="noopener noreferrer" class="btn">Open the demo</a>
        <a v-if="project.links?.paper" :href="project.links.paper" target="_blank" rel="noopener noreferrer" class="btn">Read the paper</a>
      </p>
    </main>

    <div v-else class="detail container">
      <p>This project does not exist. <NuxtLink to="/">Return to the home page.</NuxtLink></p>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { Project } from '~/types/portfolio'

const route = useRoute()
const { data: projects } = await useProjects()

const project = computed<Project | null>(() =>
  projects.value?.find(p => p.id === route.params.id) ?? null
)

const typeLabels: Record<Project['type'], string> = {
  research: 'Research project',
  industrial: 'Industrial project',
  software: 'Software project',
}

const meta = computed(() => {
  const p = project.value
  if (!p) return ''
  const status = p.status ? (p.status === 'in-progress' ? 'in progress' : 'planned') : ''
  return [typeLabels[p.type], status, plainRange(p.period)].filter(Boolean).join(', ')
})

useHead({
  title: computed(() => project.value ? `${project.value.title} | Rifqi` : 'Project')
})
</script>

<style scoped>
.detail {
  max-width: 860px;
  padding-top: 2.5rem;
  padding-bottom: 5rem;
}

.back {
  padding: 0.5rem 1.1rem;
  font-size: 0.82rem;
  margin-bottom: 2rem;
}

h1 {
  font-size: clamp(1.8rem, 4vw, 2.6rem);
  margin-top: 0.3rem;
}

h2 {
  font-size: 1.2rem;
  margin: 2.2rem 0 0.8rem;
  padding-top: 0.8rem;
  border-top: 2px solid var(--black);
}

.note {
  font-size: 0.9rem;
  color: var(--ink-soft);
  margin-top: 0.5rem;
}

.summary {
  margin-top: 1.4rem;
  font-size: 1.08rem;
}

.narrative {
  margin-top: 0.9rem;
  color: var(--ink-soft);
}

.images {
  margin: 2rem 0;
  display: grid;
  gap: 1rem;
}

.images img {
  width: 100%;
  height: auto;
  border: 1px solid var(--line);
  border-radius: 6px;
}

.stats {
  list-style: none;
  padding: 0;
  margin: 2rem 0;
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(160px, 1fr));
  gap: 1rem;
}

.stats li {
  background: var(--paper);
  border: 1px solid var(--line);
  border-radius: 4px;
  padding: 1rem 1.1rem;
}

.stats strong {
  display: block;
  font-size: 1.7rem;
  line-height: 1.1;
}

.stats span {
  font-size: 0.82rem;
  color: var(--ink-soft);
}

.highlights {
  color: var(--ink-soft);
}

.highlights li + li {
  margin-top: 0.4rem;
}

.stack {
  list-style: none;
  padding: 0;
  display: flex;
  flex-wrap: wrap;
  gap: 0.45rem;
  margin-bottom: 2rem;
}

.stack li {
  padding: 0.2rem 0.7rem;
  border: 1px solid var(--black);
  border-radius: 3px;
  font-size: 0.84rem;
  font-weight: 500;
}

.links {
  display: flex;
  flex-wrap: wrap;
  gap: 0.7rem;
}
</style>
