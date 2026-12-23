<script setup>
import { computed } from 'vue'
import projects from '@data/projects.json'
import BaseIcon from '@/components/common/BaseIcon.vue'
import ProjectFigure from '@/components/project/ProjectFigure.vue'

const props = defineProps({ id: { type: String, required: true } })

const project = computed(() => projects.find(p => p.id === props.id))
const related = computed(() => projects.find(p => p.id === project.value.related))
const next = computed(() => {
  const featured = projects.filter(p => p.images)
  const index = featured.indexOf(project.value)
  return index < 0 ? undefined : featured[(index + 1) % featured.length]
})
</script>

<template>
  <article class="detail">
    <RouterLink class="back" to="/#work">← Selected work</RouterLink>
    <div v-if="project.label" class="meta">{{ project.label }}</div>
    <h1>{{ project.title }}</h1>
    <p class="lead">{{ project.summary }}</p>
    <ProjectFigure v-if="project.images" :project="project" />
    <div class="story">
      <p v-for="paragraph in project.text" :key="paragraph">{{ paragraph }}</p>
      <div class="actions">
        <a v-if="project.paper" class="primary" :href="project.paper">Read the paper <BaseIcon name="arrow" /></a>
        <RouterLink v-if="project.research" class="primary" :to="`/#${project.id}`">Related research <BaseIcon name="arrow" /></RouterLink>
        <a v-if="project.dataset" class="secondary" :href="project.dataset">Study data <BaseIcon name="arrow" /></a>
        <RouterLink v-if="related" class="secondary" :to="`/projects/${related.id}/`">{{ related.title }} <BaseIcon name="arrow" /></RouterLink>
        <a v-if="project.code" class="secondary" :href="project.code"><BaseIcon name="github" /> Source code <BaseIcon name="arrow" /></a>
      </div>
    </div>
    <img v-if="project.support" class="support" :src="`/images/${project.support.src}`" :alt="project.support.alt" loading="lazy">
    <RouterLink v-if="next" class="next" :to="`/projects/${next.id}/`">
      <span>Next project</span><strong>{{ next.title }} →</strong>
    </RouterLink>
  </article>
</template>

<style scoped>
.detail{max-width:980px;margin:0 auto;padding:44px 0 88px}
.back{display:block;margin-bottom:60px}
.back:hover,.next:hover{color:var(--teal);text-decoration:underline;text-underline-offset:5px}
h1{font-size:clamp(46px,6.4vw,96px);margin:16px 0 24px;overflow-wrap:anywhere}
.lead{font-size:clamp(22px,2vw,30px);max-width:52ch;margin-bottom:42px}
.story{margin:55px auto;max-width:740px}
.story p{margin-bottom:20px;font-size:clamp(18px,1.6vw,22px);line-height:1.6}
.support{max-height:670px;margin:auto}
.next{display:flex;align-items:center;justify-content:space-between;margin-top:75px;border-top:1px solid var(--line);padding:28px 0;gap:25px}
.next strong{text-align:right;font-size:21px}
@media(max-width:760px){
 .detail{padding:30px 0 44px}
 .back{margin-bottom:45px}
 .story{margin:33px auto}
}
</style>
