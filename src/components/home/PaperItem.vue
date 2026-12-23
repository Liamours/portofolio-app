<script setup>
import BaseIcon from '../common/BaseIcon.vue'

defineProps({ paper: { type: Object, required: true } })
</script>

<template>
  <article :id="paper.project" class="paper">
    <img :src="`/images/${paper.image}`" :alt="paper.alt" loading="lazy">
    <div>
      <div class="meta">{{ paper.venue }} {{ paper.year }} / {{ paper.credit }}</div>
      <h4>
        <RouterLink v-if="paper.link?.startsWith('/')" :to="paper.link">{{ paper.title }} <BaseIcon name="arrow" /></RouterLink>
        <a v-else-if="paper.link" :href="paper.link">{{ paper.title }} <BaseIcon name="arrow" /></a>
        <template v-else>{{ paper.title }}</template>
      </h4>
      <p>{{ paper.about }}</p>
    </div>
  </article>
</template>

<style scoped>
.paper{display:grid;grid-template-columns:28% 1fr;gap:4%;position:relative;margin-top:28px}
img{width:100%;aspect-ratio:1.5;object-fit:cover;border-radius:4px}
.meta{text-transform:none;letter-spacing:-.01em}
h4{font-size:clamp(21px,1.65vw,26px);line-height:1.25;letter-spacing:-.028em;margin:8px 0 10px;max-width:53ch;text-wrap:pretty}
h4 a:after{content:"";position:absolute;inset:0}
h4 a:hover{color:var(--teal);text-decoration:underline;text-underline-offset:5px}
svg{width:17px;height:17px;margin-left:4px}
p{font-size:17px;max-width:62ch}
@media(max-width:760px){
 .paper{grid-template-columns:100%;gap:20px}
}
</style>
