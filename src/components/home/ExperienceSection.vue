<script setup>
import certifications from '@data/certifications.json'
import experience from '@data/experience.json'
import profile, { link } from '@/profile.js'
import BaseIcon from '../common/BaseIcon.vue'

const { education } = profile
</script>

<template>
  <section id="experience" class="band">
    <h2>Experience</h2>
    <article v-for="job in experience" :key="job.role + job.period" class="row">
      <div class="meta">{{ job.period }}</div>
      <div><h3>{{ job.role }}</h3><strong>{{ job.place }}</strong></div>
      <p>{{ job.text }}</p>
    </article>
    <div class="row education">
      <div class="meta">Education</div>
      <div><h3>{{ education.school }}</h3><strong>{{ education.degree }}</strong></div>
      <p>{{ education.text }}</p>
    </div>
    <details class="archive">
      <summary>Certifications</summary>
      <p v-for="certification in certifications" :key="certification">{{ certification }}</p>
      <a :href="link('Certificates')">View certificates <BaseIcon name="arrow" /></a>
    </details>
  </section>
</template>

<style scoped>
.meta{letter-spacing:.035em;font-size:14px}
.education{background:var(--tint);padding:32px 2%}
@media(max-width:760px){
 .education{padding:22px}
}
</style>
