<template>
  <div v-if="words.length" class="band" aria-hidden="true">
    <div class="track">
      <span v-for="(w, i) in loop" :key="i" class="word">{{ w }}</span>
    </div>
  </div>
</template>

<script setup lang="ts">
const { data: skills } = await useSkills()

const words = computed(() => (skills.value ?? []).filter(s => s.priority === 'primary').map(s => s.category))
const loop = computed(() => [...words.value, ...words.value, ...words.value, ...words.value])
</script>

<style scoped>
.band {
  background: var(--teal-deep);
  color: var(--white);
  overflow: hidden;
  padding: 1.1rem 0;
  border-block: 6px solid var(--ink);
}

.track {
  display: flex;
  width: max-content;
  animation: slide 38s linear infinite;
}

.band:hover .track {
  animation-play-state: paused;
}

.word {
  font-size: clamp(1.6rem, 3.4vw, 2.6rem);
  font-weight: 700;
  white-space: nowrap;
  padding-right: 3.2rem;
  position: relative;
}

.word::after {
  content: '';
  position: absolute;
  right: 1.2rem;
  top: 50%;
  width: 0.7rem;
  height: 0.7rem;
  margin-top: -0.35rem;
  background: var(--accent-light);
  transform: rotate(45deg);
}

@keyframes slide {
  to { transform: translateX(-50%); }
}
</style>
