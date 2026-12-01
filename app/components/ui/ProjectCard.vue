<template>
  <li class="project-card">
    <NuxtLink :to="`/projects/${project.id}`" class="media" :aria-label="project.title">
      <img v-if="project.images?.length" :src="project.images[0]" :alt="project.title" loading="lazy" />
      <span v-else class="placeholder">{{ project.type }}</span>
    </NuxtLink>

    <div class="body">
      <h3>{{ project.title }}</h3>
      <p class="meta">
        <span class="chip">{{ project.type }}</span>
        <span v-if="project.status" class="chip chip--open">{{ project.status === 'in-progress' ? 'In Progress' : 'Planned' }}</span>
        <span v-if="project.period" class="period">{{ project.period }}</span>
      </p>
      <p class="summary">{{ project.summary }}</p>
      <NuxtLink :to="`/projects/${project.id}`" class="btn">More info</NuxtLink>
    </div>
  </li>
</template>

<script setup lang="ts">
import type { Project } from '~/types/portfolio'
defineProps<{ project: Project }>()
</script>

<style scoped>
.project-card {
  list-style: none;
  display: grid;
  grid-template-columns: minmax(0, 0.9fr) minmax(0, 1.1fr);
  gap: 2.5rem;
  align-items: center;
}

.project-card:nth-child(even) .media { order: 2; }

.media {
  display: block;
  aspect-ratio: 4 / 3;
  border-radius: 28px;
  overflow: hidden;
  background: var(--teal-deep);
}

.media img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  transition: transform 0.4s ease;
}

.media:hover img {
  transform: scale(1.04);
}

.placeholder {
  display: grid;
  place-items: center;
  width: 100%;
  height: 100%;
  color: var(--cyan);
  font-size: 1.6rem;
  font-weight: 700;
  text-transform: capitalize;
}

h3 {
  font-size: clamp(1.2rem, 2vw, 1.55rem);
}

.meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  margin: 0.7rem 0 0.9rem;
}

.period {
  font-size: 0.82rem;
  color: var(--ink-soft);
}

.summary {
  color: var(--ink-soft);
  font-size: 0.95rem;
  margin-bottom: 1.3rem;
}

@media (max-width: 820px) {
  .project-card { grid-template-columns: 1fr; gap: 1.2rem; }
  .project-card:nth-child(even) .media { order: 0; }
}
</style>
