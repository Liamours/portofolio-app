<template>
  <section id="projects" class="section projects">
    <div class="container">
      <h2 class="section-title">Projects</h2>
      <ul v-if="featured.length" class="project-list">
        <ProjectCard v-for="p in featured" :key="p.id" :project="p" />
      </ul>
    </div>
  </section>
</template>

<script setup lang="ts">
import type { Project } from '~/types/portfolio'

const { data: projects } = await useProjects()

const featured = computed<Project[]>(() =>
  (projects.value ?? []).filter(p => p.featured)
)
</script>

<style scoped>
.projects {
  padding-top: 5.5rem;
}

.project-list {
  list-style: none;
  padding-left: 0;
  display: grid;
  gap: 4.5rem;
}
</style>
