<template>
  <section id="hero" class="hero">
    <div v-if="hero" class="container hero-grid">
      <div class="hero-text">
        <h1>{{ hero.name }}</h1>
        <p class="role">{{ hero.title }}</p>
        <p v-if="hero.tagline" class="tagline">{{ hero.tagline }}</p>

        <div class="actions">
          <a href="#projects" class="btn">View my projects</a>
          <a href="#contact" class="btn btn--ghost">Get in touch</a>
        </div>

        <ul class="links">
          <li v-for="link in hero.links" :key="link.label">
            <a :href="link.url" target="_blank" rel="noopener noreferrer">
              <Icon :name="iconFor(link.label)" size="20" />
              <span>{{ link.label }}</span>
            </a>
          </li>
        </ul>
      </div>

      <div class="photo-panel">
        <img src="/images/me.png" alt="M. Rifqi Dzaky Azhad" class="hero-photo" width="1500" height="2000" />
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
const { data: hero } = await useHero()

const icons: Record<string, string> = {
  GitHub: 'ph:github-logo-fill',
  LinkedIn: 'ph:linkedin-logo-fill',
  ORCID: 'simple-icons:orcid',
  Email: 'ph:envelope-simple-fill',
  Certificates: 'ph:certificate-fill',
}
const iconFor = (label: string) => icons[label] ?? 'ph:link-bold'
</script>

<style scoped>
.hero {
  padding: 4rem 0 4.5rem;
  background: var(--white);
}

.hero-grid {
  display: grid;
  grid-template-columns: minmax(0, 1.25fr) minmax(0, 0.75fr);
  gap: 3.5rem;
  align-items: center;
}

h1 {
  font-size: clamp(2.5rem, 5.4vw, 4rem);
  line-height: 1.05;
}

.role {
  margin-top: 1rem;
  font-size: clamp(1.1rem, 2vw, 1.4rem);
  font-weight: 600;
  color: var(--teal-dark);
}

.tagline {
  max-width: 36rem;
  margin-top: 1.2rem;
  color: var(--ink-soft);
}

.actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.8rem;
  margin-top: 2rem;
}

.links {
  list-style: none;
  padding: 0;
  display: flex;
  flex-wrap: wrap;
  gap: 0.6rem 1.6rem;
  margin-top: 1.8rem;
  padding-top: 1.2rem;
  border-top: 1px solid var(--line);
}

.links a {
  display: inline-flex;
  align-items: center;
  gap: 0.45rem;
  font-weight: 500;
  font-size: 0.92rem;
}

.photo-panel {
  background: var(--teal-dark);
  border-radius: 8px;
  padding: 1.5rem 1.5rem 0;
  overflow: hidden;
}

.hero-photo {
  width: 100%;
  height: auto;
}

@media (max-width: 860px) {
  .hero { padding: 2.5rem 0 3rem; }
  .hero-grid { grid-template-columns: 1fr; gap: 2.2rem; }
  .photo-panel { max-width: 22rem; }
}
</style>
