<script setup>
import awards from '@data/awards.json'
</script>

<template>
  <section id="awards" class="band">
    <h2>Awards</h2>
    <article v-for="award in awards" :key="award.name" class="row">
      <img :src="`/images/${award.image}`" :alt="`${award.name} team`" loading="lazy">
      <div><h3>{{ award.name }} {{ award.year }}</h3><strong>{{ award.prize }}</strong></div>
      <p>{{ award.text }}</p>
    </article>
  </section>
</template>

<style scoped>
.row{align-items:center}
img{width:100%;aspect-ratio:1.62;object-fit:cover;object-position:50% 36%;border-radius:4px}
.row:last-child img{object-position:50% 32%}
@media(max-width:760px){
 img{max-height:310px}
}
</style>
