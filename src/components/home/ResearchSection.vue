<script setup>
import papers from '@data/papers.json'
import { link } from '@/profile.js'
import BaseIcon from '../common/BaseIcon.vue'
import PaperItem from './PaperItem.vue'

const areas = [...new Set(papers.map(p => p.area))]
</script>

<template>
  <section id="research" class="band">
    <div class="section-head">
      <h2 id="publications">Research</h2>
      <a class="more" :href="link('ORCID')">ORCID <BaseIcon name="arrow" /></a>
    </div>
    <div v-for="area in areas" :key="area" class="area">
      <h3>{{ area }}</h3>
      <PaperItem v-for="paper in papers.filter(p => p.area === area)" :key="paper.title" :paper="paper" />
    </div>
  </section>
</template>

<style scoped>
#research{margin-inline:calc(0px - var(--outer));padding-inline:var(--outer);background:var(--paper)}
.more{display:flex;align-items:center;gap:9px;font-weight:650}
.more svg{width:17px;height:17px}
.more:hover{color:var(--teal);text-decoration:underline;text-underline-offset:5px}
.area{--pattern:#15554e url(@/assets/patterns/gradient.svg);border-top:1px solid var(--line);padding:34px 0}
.area:nth-of-type(odd){--pattern:#121315 url(@/assets/patterns/squares-black.svg)}
h3{font-size:clamp(24px,2.2vw,34px)}
@media(max-width:760px){
 .section-head{align-items:center}
 .area{padding:28px 0}
}
</style>
