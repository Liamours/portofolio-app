<script setup>
import SiteFooter from './components/layout/SiteFooter.vue'
import SiteHeader from './components/layout/SiteHeader.vue'
</script>

<template>
  <a class="skip" href="#main">Skip to content</a>
  <SiteHeader />
  <main id="main" class="wrap">
    <RouterView />
  </main>
  <SiteFooter />
</template>

<style scoped>
.skip:focus{z-index:2;clip-path:none;background:var(--page);width:auto;height:auto;top:1rem;left:1rem;padding:.5rem}
</style>
