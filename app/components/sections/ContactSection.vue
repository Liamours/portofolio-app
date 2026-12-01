<template>
  <section id="contact" class="section contact">
    <div class="container">
      <div class="card">
        <div>
          <h2>Contact Me</h2>
          <p>Available for internships and research collaborations. Medical imaging, ML engineering, full-stack deployment.</p>
          <a v-if="email" :href="email" class="btn btn--accent">Send an email</a>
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
  Email: 'ph:envelope-simple-fill',
  Certificates: 'ph:certificate-fill',
}
const iconFor = (label: string) => icons[label] ?? 'ph:link-bold'
</script>

<style scoped>
.contact {
  padding-bottom: 5.5rem;
}

.card {
  display: grid;
  grid-template-columns: minmax(0, 1.1fr) minmax(0, 1fr);
  gap: 2.5rem;
  align-items: center;
  background: var(--teal-deep);
  color: var(--white);
  border-radius: 22px;
  padding: 3rem;
}

h2 {
  font-size: clamp(1.8rem, 3.4vw, 2.4rem);
  margin-bottom: 0.8rem;
}

p {
  color: #cfe3e5;
  margin-bottom: 1.6rem;
}

.btn--accent {
  background: var(--accent);
  border-color: var(--accent);
  color: var(--white);
}

.btn--accent:hover {
  background: var(--white);
  border-color: var(--white);
  color: var(--ink);
}

.links {
  list-style: none;
  padding: 0;
  display: grid;
  gap: 0.9rem;
}

.links a {
  display: flex;
  align-items: center;
  gap: 0.9rem;
  color: var(--white);
  text-decoration: none;
  font-weight: 500;
  word-break: break-all;
}

.links a:hover span {
  color: var(--accent-light);
}

@media (max-width: 820px) {
  .card { grid-template-columns: 1fr; padding: 2rem 1.5rem; gap: 2rem; }
}
</style>
