<script setup>
import { computed, ref } from 'vue'
import projects from '@data/projects.json'
import BaseIcon from '../common/BaseIcon.vue'
import ProjectCard from '../project/ProjectCard.vue'

const featured = projects.filter(p => p.images)
const others = projects.filter(p => !p.images)
const filter = ref('All')
const shown = computed(() => featured.filter(p => filter.value === 'All' || p.kind === filter.value))
</script>

<template>
  <section id="work" class="works">
    <div class="section-head">
      <h2 id="projects">Selected work</h2>
      <fieldset>
        <legend class="sr">Filter projects</legend>
        <label v-for="name in ['All', 'Research', 'Engineering']" :key="name">
          <input v-model="filter" class="sr" type="radio" name="filter" :value="name"><span>{{ name }}</span>
        </label>
      </fieldset>
    </div>
    <div class="gallery">
      <ProjectCard v-for="project in shown" :key="project.id" :project="project" />
    </div>
    <details class="archive">
      <summary>More projects</summary>
      <RouterLink v-for="project in others" :key="project.id" :to="`/projects/${project.id}/`">{{ project.title }} <BaseIcon name="arrow" /></RouterLink>
    </details>
  </section>
</template>

<style scoped>
.works{padding-block:clamp(56px,5.5vw,88px)}
fieldset{display:flex;align-items:center;padding:0;border:0;gap:6px}
label{cursor:pointer;position:relative}
span{display:block;padding:9px 18px;font-size:15px;font-weight:550;border-radius:30px}
input:checked+span{color:var(--page);background:var(--ink)}
input:focus-visible+span{outline:3px solid var(--coral);outline-offset:5px}
label:hover span{box-shadow:inset 0 0 0 1px var(--line)}
.gallery{display:grid;grid-template-columns:1fr 1fr;gap:49px 34px}
@media(max-width:760px){
 fieldset{gap:3px}
 span{font-size:14px;padding:8px 15px}
 .gallery{grid-template-columns:100%;gap:38px 20px}
}
@media(max-width:390px){
 span{padding-inline:12px}
}
</style>
