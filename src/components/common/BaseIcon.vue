<script>
const icons = {
  arrow: 'M5 19 19 5M6 5h13v13',
  pin: 'M20 10c0 6-8 12-8 12S4 16 4 10a8 8 0 1116 0M15 10a3 3 0 11-6 0 3 3 0 016 0',
  sun: 'M16 12a4 4 0 11-8 0 4 4 0 018 0M12 2v2M12 20v2M2 12h2M20 12h2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4',
  moon: 'M20.5 14.5A8.5 8.5 0 019.5 3.5a8.5 8.5 0 1011 11Z',
  download: 'M12 3v12m-5-5 5 5 5-5M4 15v5h16v-5',
  github: 'M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38v-1.49c-2.23.48-2.7-1.08-2.7-1.08-.36-.93-.88-1.17-.88-1.17-.73-.5.05-.49.05-.49.8.06 1.22.83 1.22.83.72 1.23 1.88.88 2.34.67.07-.52.28-.88.51-1.08-1.78-.2-3.65-.89-3.65-3.96 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.22 2.2.82A7.6 7.6 0 018 3.72a7.6 7.6 0 012 .27c1.52-1.04 2.19-.82 2.19-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.28.82 2.15 0 3.08-1.88 3.75-3.66 3.95.29.25.54.74.54 1.49v2.33c0 .21.15.46.55.38A8 8 0 008 0Z',
}
</script>

<script setup>
defineProps({ name: { type: String, required: true } })
</script>

<template>
  <svg v-if="name === 'github'" viewBox="0 0 16 16" width="20" height="20" fill="currentColor" aria-hidden="true">
    <path :d="icons.github" />
  </svg>
  <svg v-else viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" stroke-linecap="round" aria-hidden="true">
    <path :d="icons[name]" />
  </svg>
</template>
