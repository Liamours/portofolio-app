<template>
  <nav class="navbar" aria-label="Sections">
    <div class="nav-inner">
      <NuxtLink to="/" class="brand">M. Rifqi Dzaky Azhad</NuxtLink>
      <div class="nav-links">
        <NuxtLink v-for="link in navLinks" :key="link.href" :to="link.href" class="nav-link">
          {{ link.label }}
        </NuxtLink>
      </div>
    </div>
  </nav>
</template>

<script setup lang="ts">
const navLinks = [
  { href: '/#about',        label: 'About' },
  { href: '/#projects',     label: 'Projects' },
  { href: '/#experience',   label: 'Experience' },
  { href: '/#publications', label: 'Publications' },
  { href: '/#skills',       label: 'Skills' },
  { href: '/#contact',      label: 'Contact' },
]
</script>

<style scoped>
.navbar {
  position: sticky;
  top: 0;
  z-index: 10;
  background: var(--white);
  border-bottom: 1px solid var(--black);
}

.nav-inner {
  max-width: 1120px;
  margin: 0 auto;
  padding: 0.8rem 1.5rem;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1.5rem;
}

.brand {
  font-weight: 700;
  font-size: 0.98rem;
  color: var(--black);
  text-decoration: none;
  white-space: nowrap;
}

.brand:hover {
  color: var(--accent);
}

.nav-links {
  display: flex;
  gap: 1.4rem;
  overflow-x: auto;
  scrollbar-width: none;
}

.nav-link {
  color: var(--ink-soft);
  font-size: 0.88rem;
  font-weight: 500;
  text-decoration: none;
  white-space: nowrap;
  padding: 0.2rem 0;
  border-bottom: 2px solid transparent;
  transition: border-color 0.2s ease, color 0.2s ease;
}

.nav-link:hover {
  color: var(--black);
  border-bottom-color: var(--accent);
}

@media (max-width: 760px) {
  .nav-inner { padding: 0.7rem 1.1rem; flex-direction: column; align-items: flex-start; gap: 0.4rem; }
}
</style>
