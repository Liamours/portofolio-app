<template>
  <section id="skills" class="section section--tint">
    <div class="container section-grid">
      <h2 class="section-title">Skills</h2>
      <div class="groups">
        <div v-for="group in skills" :key="group.category" class="group">
          <h3>{{ group.category }}</h3>
          <ul class="items" :class="{ stacked: group.category === 'Certifications' }">
            <li v-for="item in group.items" :key="item">{{ plainCredential(item) }}</li>
          </ul>
        </div>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
const { data: skills } = await useSkills()
</script>

<style scoped>
.groups {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 2rem 3rem;
}

.group {
  padding-top: 0.9rem;
  border-top: 2px solid var(--black);
}

h3 {
  font-size: 0.98rem;
  margin-bottom: 0.8rem;
}

.items {
  list-style: none;
  padding: 0;
  display: flex;
  flex-wrap: wrap;
  gap: 0.45rem;
}

.items li {
  padding: 0.2rem 0.7rem;
  border-radius: 3px;
  border: 1px solid var(--black);
  background: var(--white);
  font-size: 0.84rem;
  font-weight: 500;
}

.items.stacked {
  flex-direction: column;
}

.items.stacked li {
  border-color: var(--line);
  width: 100%;
}

@media (max-width: 640px) {
  .groups { grid-template-columns: 1fr; }
}
</style>
