<template>
  <div>
    <NavBar />

    <main v-if="project" class="detail container">
      <NuxtLink to="/#projects" class="btn btn--ghost back">Back to projects</NuxtLink>

      <h1>{{ project.title }}</h1>
      <p class="meta">
        <span class="chip">{{ project.type }}</span>
        <span v-if="project.status" class="chip chip--open">{{ project.status === 'in-progress' ? 'In Progress' : 'Planned' }}</span>
        <span v-if="project.period" class="period">{{ project.period }}</span>
      </p>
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

      <ul class="highlights">
        <li v-for="(h, i) in project.highlights" :key="i">{{ h }}</li>
      </ul>

      <ul class="stack">
        <li v-for="s in project.stack" :key="s" class="chip">{{ s }}</li>
      </ul>

      <p class="links">
        <a v-if="project.links?.github" :href="project.links.github" target="_blank" rel="noopener noreferrer" class="btn">GitHub</a>
        <a v-if="project.links?.demo" :href="project.links.demo" target="_blank" rel="noopener noreferrer" class="btn">Demo</a>
        <a v-if="project.links?.paper" :href="project.links.paper" target="_blank" rel="noopener noreferrer" class="btn">Paper</a>
      </p>
    </main>

    <div v-else class="detail container">
      <p>Project not found. <NuxtLink to="/">Go home</NuxtLink></p>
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
  padding: 0.45rem 1.1rem;
  font-size: 0.8rem;
  margin-bottom: 1.8rem;
}

h1 {
  font-size: clamp(1.8rem, 4vw, 2.6rem);
}

.meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  margin: 0.9rem 0 0.5rem;
}

.period,
.note {
  font-size: 0.88rem;
  color: var(--ink-soft);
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
  border-radius: 18px;
}

.stats {
  list-style: none;
  padding: 0;
  margin: 2rem 0;
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
  gap: 1rem;
}

.stats li {
  background: var(--cyan-pale);
  border-radius: 12px;
  padding: 1rem 1.1rem;
}

.stats strong {
  display: block;
  font-size: 1.7rem;
  line-height: 1.1;
  color: var(--teal-deep);
}

.stats span {
  font-size: 0.8rem;
  color: var(--ink-soft);
}

.highlights {
  margin: 1.5rem 0;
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
  gap: 0.4rem;
  margin-bottom: 1.8rem;
}

.links {
  display: flex;
  flex-wrap: wrap;
  gap: 0.7rem;
}
</style>
