<script setup>
import BaseIcon from '../common/BaseIcon.vue'
import ProjectFigure from './ProjectFigure.vue'

defineProps({ project: { type: Object, required: true } })
</script>

<template>
  <RouterLink :class="['project', { wide: project.banner }]" :to="`/projects/${project.id}/`">
    <template v-if="project.banner">
      <h3><img :src="`/images/${project.banner}`" :alt="project.title" width="1440" height="360"></h3>
      <div class="caption"><p>{{ project.summary }}</p><BaseIcon name="arrow" /></div>
    </template>
    <template v-else>
      <ProjectFigure :project="project" />
      <div class="head"><h3>{{ project.title }}</h3><BaseIcon name="arrow" /></div>
      <p>{{ project.summary }}</p>
    </template>
  </RouterLink>
</template>

<style scoped>
p{max-width:49ch}
.head,.caption{display:flex;align-items:center}
.head{justify-content:space-between;margin:21px 0 10px;gap:16px}
.head svg{width:25px;height:25px;color:var(--teal);transition:transform .22s}
.project:hover h3{color:var(--teal)}
.project:hover .head svg{transform:translate(2px,-3px)}
.project:hover :deep(.frame:not(.fatigue-detection) img){transform:scale(1.025)}
.wide{grid-column:1/-1;display:grid;grid-template-columns:62% 1fr;align-items:center;gap:4%}
.wide img{width:100%;height:auto}
.caption{gap:14px}
.caption svg{width:24px;height:24px}
.caption p{font-size:clamp(18px,1.55vw,24px);color:var(--ink);line-height:1.35}
.wide:hover p{text-decoration:underline;text-underline-offset:4px}
@media(max-width:760px){
 .head{margin:17px 0 8px}
 .wide{display:block}
 .caption{margin-top:15px}
}
</style>
