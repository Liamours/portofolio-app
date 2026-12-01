<template>
  <section id="about" class="section about">
    <div class="container">
      <h2 class="section-title">About Me</h2>
      <div v-if="about" class="about-grid">
        <div class="about-text">
          <p>{{ about.bio }}</p>
          <dl class="facts">
            <div>
              <dt>Studying</dt>
              <dd>{{ about.institution }}</dd>
            </div>
            <div>
              <dt>Graduation</dt>
              <dd>{{ about.graduation }}</dd>
            </div>
            <div>
              <dt>GPA</dt>
              <dd>{{ about.gpa }}</dd>
            </div>
          </dl>
        </div>
        <img src="/images/ailab/ailab-coordinator.jpg" alt="The AI laboratory study group in matching jackets" class="about-photo" />
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
const { data: about } = await useAbout()
</script>

<style scoped>
.about {
  padding-top: 6rem;
  padding-bottom: 6.5rem;
}

.about-grid {
  display: grid;
  grid-template-columns: minmax(0, 1.25fr) minmax(0, 0.9fr);
  gap: 3.5rem;
  align-items: center;
}

.about-text p {
  color: var(--ink-soft);
}

.facts {
  display: grid;
  grid-template-columns: repeat(3, auto);
  justify-content: start;
  gap: 1rem 2rem;
  margin-top: 1.8rem;
  padding-top: 1.4rem;
  border-top: 1px solid var(--line);
}

dt {
  font-size: 0.72rem;
  font-weight: 600;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--teal);
}

dd {
  font-weight: 600;
}

.about-photo {
  width: 100%;
  aspect-ratio: 4 / 5;
  object-fit: cover;
  object-position: 50% 62%;
  border-radius: 28px;
  filter: grayscale(1) contrast(1.05);
  box-shadow: -12px 12px 0 var(--cyan);
}

@media (max-width: 820px) {
  .about-grid { grid-template-columns: 1fr; gap: 2.4rem; }
  .facts { grid-template-columns: 1fr 1fr; }
  .about-photo { aspect-ratio: 4 / 3; }
}
</style>
