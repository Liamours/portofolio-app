<template>
  <section id="skills" class="section skills">
    <div class="container">
      <h2 class="section-title">Skills</h2>
      <div class="groups">
        <div v-for="group in skills" :key="group.category" class="group" :class="{ primary: group.priority === 'primary' }">
          <h3>{{ group.category }}</h3>
          <ul class="items">
            <li v-for="item in group.items" :key="item">{{ item }}</li>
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
.skills {
  padding: 4.5rem 0;
}

.groups {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 1.6rem 3rem;
  max-width: 900px;
  margin: 0 auto;
}

.group {
  padding-top: 0.9rem;
  border-top: 2px solid var(--line);
}

.group.primary {
  border-top-color: var(--teal);
}

h3 {
  font-size: 0.95rem;
  margin-bottom: 0.7rem;
}

.items {
  list-style: none;
  padding: 0;
  display: flex;
  flex-wrap: wrap;
  gap: 0.4rem;
}

.items li {
  padding: 0.18rem 0.65rem;
  border-radius: 6px;
  border: 1.5px solid var(--line);
  font-size: 0.82rem;
  font-weight: 500;
}

.primary .items li {
  background: var(--cyan-pale);
  border-color: var(--cyan-pale);
  color: var(--teal-deep);
}

@media (max-width: 640px) {
  .groups { grid-template-columns: 1fr; }
}
</style>
