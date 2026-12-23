<script setup>
import BaseIcon from '../common/BaseIcon.vue'

function switchMode() {
  const root = document.documentElement
  root.dataset.mode = root.dataset.mode === 'light' ? 'dark' : 'light'
  try { localStorage.mode = root.dataset.mode } catch {} // private windows can refuse storage
}
</script>

<template>
  <button class="mode" type="button" aria-label="Switch between dark and light mode" @click="switchMode">
    <BaseIcon name="sun" class="on-dark" />
    <BaseIcon name="moon" class="on-light" />
  </button>
</template>

<style scoped>
.mode{display:flex;padding:8px;margin-left:-8px;border:0;border-radius:50%;background:none;color:inherit;cursor:pointer}
.mode:hover{background:var(--tint)}
:root:not([data-mode]) .mode{display:none}
@media(max-width:760px){
 .mode{margin-left:auto}
}
</style>
