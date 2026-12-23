<script setup>
defineProps({ project: { type: Object, required: true } })
</script>

<template>
  <figure :class="['frame', project.id]">
    <img v-for="image in project.images" :key="image.src" :src="`/images/${image.src}`" :alt="image.alt" loading="lazy">
  </figure>
</template>

<style scoped>
.frame{display:flex;align-items:center;justify-content:center;overflow:hidden;aspect-ratio:1.95;position:relative;background:#121315;border-radius:4px;gap:6%}
img{width:100%;height:100%;object-fit:cover;transition:transform .4s}
.scintiground{background:#090b0b}
.scintiground img{width:97%;object-fit:contain;filter:contrast(1.14)}
.bht-nexus{background:white url(@/assets/patterns/mesh-white.svg) center/cover}
.bht-nexus img{width:79%;height:auto}
.telplastina{background:#15554e url(@/assets/patterns/gradient.svg) right center/cover}
.telplastina img{width:auto;height:90%;object-fit:contain}
.bht-nexus img,.telplastina img{box-shadow:0 10px 26px #0004;border:5px solid #15181b;border-radius:9px}
.fatigue-detection,.chest-xrays{background:#121315 url(@/assets/patterns/squares-black.svg) center/cover}
.fatigue-detection img{height:88%;width:auto;border:4px solid white;transform:rotate(-3deg)}
.fatigue-detection img+img{transform:rotate(3deg)}
.chest-xrays img{width:auto;height:92%;object-fit:contain}
</style>
