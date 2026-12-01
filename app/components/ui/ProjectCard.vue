<template>
  <li class="project-card" :class="{ 'has-image': project.images?.length }">
    <NuxtLink v-if="project.images?.length" :to="`/projects/${project.id}`" class="media" :aria-label="`Open ${project.title}`">
      <img :src="project.images[0]" :alt="project.title" loading="lazy" />
    </NuxtLink>

    <div class="body">
      <p class="label">{{ meta }}</p>
      <h3>{{ project.title }}</h3>
      <p class="summary">{{ project.summary }}</p>
      <NuxtLink :to="`/projects/${project.id}`" class="btn btn--ghost">Read about this project</NuxtLink>
    </div>
  </li>
</template>

<script setup lang="ts">
import type { Project } from '~/types/portfolio'

const props = defineProps<{ project: Project }>()

const typeLabels: Record<Project['type'], string> = {
  research: 'Research project',
  industrial: 'Industrial project',
  software: 'Software project',
}

const meta = computed(() => {
  const p = props.project
  const status = p.status ? (p.status === 'in-progress' ? 'in progress' : 'planned') : ''
  return [typeLabels[p.type], status, plainRange(p.period)].filter(Boolean).join(', ')
})
</script>

<style scoped>
.project-card {
  list-style: none;
  display: grid;
  gap: 2rem;
  padding: 2.2rem 0;
  border-top: 1px solid var(--black);
}

.project-card.has-image {
  grid-template-columns: minmax(0, 0.9fr) minmax(0, 1.1fr);
  align-items: start;
}

.media {
  display: block;
  background: var(--paper);
  border: 1px solid var(--line);
  border-radius: 6px;
  padding: 0.6rem;
}

.media img {
  width: 100%;
  max-height: 22rem;
  object-fit: contain;
}

h3 {
  font-size: clamp(1.2rem, 2vw, 1.5rem);
  margin: 0.3rem 0 0.8rem;
}

.summary {
  color: var(--ink-soft);
  margin-bottom: 1.3rem;
}

@media (max-width: 860px) {
  .project-card.has-image { grid-template-columns: 1fr; gap: 1.2rem; }
}
</style>
