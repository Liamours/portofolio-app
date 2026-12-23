<script setup>
import tools from '@data/tools.json'
</script>

<template>
  <section id="skills" class="tools" aria-label="Tools">
    <template v-for="tool in tools" :key="tool.name">
      <img v-if="tool.dark_image" class="on-dark" :src="`/images/${tool.dark_image}`" :alt="tool.name" :title="tool.name" loading="lazy">
      <img :class="{ 'on-light': tool.dark_image }" :src="`/images/${tool.image}`" :alt="tool.name" :title="tool.name" loading="lazy">
    </template>
  </section>
</template>

<style scoped>
.tools{display:flex;align-items:center;gap:26px;padding:0 0 72px;flex-wrap:wrap;justify-content:space-evenly}
img{height:38px;max-width:111px;object-fit:contain}
@media(max-width:950px){
 .tools{display:grid;grid-template-columns:repeat(5,1fr);justify-items:center}
}
@media(max-width:760px){
 .tools{gap:17px}
 img{width:100%;height:33px}
}
</style>
