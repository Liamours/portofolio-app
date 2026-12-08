<template>
  <section id="contact" class="section section--dark">
    <div class="container section-grid">
      <h2 class="section-title">Contact</h2>

      <div class="contact-body">
        <div>
          <p class="lead">I am available for internships and research collaborations in medical imaging, machine learning engineering and full-stack deployment.</p>
          <a v-if="email" :href="email" class="btn btn--light">Send me an email</a>
        </div>

        <ul v-if="hero" class="links">
          <li v-for="link in hero.links" :key="link.label">
            <a :href="link.url" target="_blank" rel="noopener noreferrer">
              <Icon :name="iconFor(link.label)" size="22" />
              <span>{{ link.url.startsWith('mailto:') ? link.url.replace('mailto:', '') : link.label }}</span>
            </a>
          </li>
        </ul>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
const { data: hero } = await useHero()

const email = computed(() => hero.value?.links.find(l => l.url.startsWith('mailto:'))?.url ?? '')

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
.contact-body {
  display: grid;
  grid-template-columns: minmax(0, 1.1fr) minmax(0, 0.9fr);
  gap: 2.5rem;
  align-items: start;
}

.lead {
  font-size: 1.1rem;
  margin-bottom: 1.6rem;
  color: #dcdfe0;
}

.btn--light {
  background: var(--white);
  border-color: var(--white);
  color: var(--black);
}

.btn--light:hover {
  background: var(--accent-light);
  border-color: var(--accent-light);
  color: var(--black);
}

.links {
  list-style: none;
  padding: 0;
  display: grid;
}

.links li + li {
  border-top: 1px solid #3a3d3f;
}

.links a {
  display: flex;
  align-items: center;
  gap: 0.9rem;
  padding: 0.85rem 0;
  color: var(--white);
  text-decoration: none;
  font-weight: 500;
  word-break: break-all;
}

.links a:hover span {
  color: var(--accent-light);
}

@media (max-width: 860px) {
  .contact-body { grid-template-columns: 1fr; gap: 2rem; }
}
</style>
