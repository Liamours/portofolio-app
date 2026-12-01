<template>
  <section id="about" class="section section--tint">
    <div class="container section-grid">
      <h2 class="section-title">About</h2>

      <div v-if="about" class="about-body">
        <div class="about-text">
          <p>{{ about.bio }}</p>
          <table class="facts">
            <tbody>
              <tr>
                <th scope="row">Degree program</th>
                <td>{{ about.institution }}</td>
              </tr>
              <tr>
                <th scope="row">Graduation</th>
                <td>{{ about.graduation }}</td>
              </tr>
              <tr>
                <th scope="row">GPA</th>
                <td>{{ about.gpa }}</td>
              </tr>
            </tbody>
          </table>
        </div>

        <figure class="about-figure">
          <img src="/images/ailab/ailab-coordinator.jpg" alt="Five members of the AI laboratory study group standing in a row" width="900" height="1200" loading="lazy" />
          <figcaption>The AI laboratory study group at Telkom University.</figcaption>
        </figure>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
const { data: about } = await useAbout()
</script>

<style scoped>
.about-body {
  display: grid;
  grid-template-columns: minmax(0, 1.2fr) minmax(0, 0.8fr);
  gap: 3rem;
  align-items: start;
}

.about-text p {
  color: var(--ink-soft);
}

.facts {
  width: 100%;
  margin-top: 1.8rem;
  border-collapse: collapse;
  background: var(--white);
}

.facts th,
.facts td {
  text-align: left;
  padding: 0.7rem 1rem;
  border: 1px solid var(--line);
  font-size: 0.92rem;
}

.facts th {
  width: 11rem;
  font-weight: 600;
  background: var(--paper);
}

.about-figure img {
  width: 100%;
  height: auto;
  border: 1px solid var(--line);
  border-radius: 6px;
}

figcaption {
  margin-top: 0.6rem;
  font-size: 0.85rem;
  color: var(--ink-soft);
}

@media (max-width: 860px) {
  .about-body { grid-template-columns: 1fr; gap: 2rem; }
  .about-figure { max-width: 24rem; }
}
</style>
