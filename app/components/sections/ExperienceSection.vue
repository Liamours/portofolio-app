<template>
  <section id="experience" class="section experience">
    <div class="container">
      <h2 class="section-title">Experience</h2>
      <ol class="timeline">
        <li v-for="(item, i) in portfolioItems" :key="i" class="entry">
          <p class="period">{{ item.period }}</p>
          <div>
            <h3>{{ item.role }}</h3>
            <p class="org">{{ item.organization }}</p>
            <ul>
              <li v-for="(h, j) in item.highlights" :key="j">{{ h }}</li>
            </ul>
          </div>
        </li>
      </ol>
    </div>
  </section>
</template>

<script setup lang="ts">
const { data: experience } = await useExperience()

const portfolioItems = computed(() =>
  (experience.value ?? []).filter(e => e.portfolio)
)
</script>

<style scoped>
.experience {
  background: var(--cyan-pale);
  padding: 4.5rem 0;
}

.timeline {
  list-style: none;
  max-width: 860px;
  margin: 0 auto;
  padding: 0;
}

.entry {
  display: grid;
  grid-template-columns: 9.5rem minmax(0, 1fr);
  gap: 1.5rem;
  padding: 1.6rem 0;
  border-top: 1px solid var(--teal);
}

.entry:last-child {
  border-bottom: 1px solid var(--teal);
}

.period {
  font-size: 0.85rem;
  font-weight: 600;
  color: var(--teal);
  padding-top: 0.2rem;
}

h3 {
  font-size: 1.15rem;
}

.org {
  font-size: 0.92rem;
  color: var(--ink-soft);
  margin-bottom: 0.6rem;
}

ul {
  font-size: 0.92rem;
  color: var(--ink-soft);
}

ul li + li {
  margin-top: 0.3rem;
}

@media (max-width: 640px) {
  .entry { grid-template-columns: 1fr; gap: 0.3rem; }
}
</style>
