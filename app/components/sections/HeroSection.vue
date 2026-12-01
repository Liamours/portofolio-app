<template>
  <section id="hero" class="hero">
    <div v-if="hero" class="container hero-grid">
      <div class="photo-wrap">
        <img src="/images/me.png" alt="M. Rifqi Dzaky Azhad" class="hero-photo" />
      </div>

      <div class="hero-text">
        <p class="hello">Hello, my name is</p>
        <h1>{{ hero.name }}</h1>
        <p class="role">{{ role }}</p>
        <p v-if="affiliation" class="affiliation">{{ affiliation }}</p>
        <p v-if="hero.tagline" class="tagline">{{ hero.tagline }}</p>

        <div class="actions">
          <a href="#projects" class="btn">See projects</a>
          <a href="#contact" class="btn btn--ghost">Contact</a>
        </div>

        <ul class="socials">
          <li v-for="link in hero.links" :key="link.label">
            <a :href="link.url" target="_blank" rel="noopener noreferrer" :aria-label="link.label" :title="link.label">
              <Icon :name="iconFor(link.label)" size="22" />
            </a>
          </li>
        </ul>
      </div>
    </div>

    <a href="#about" class="scroll-hint" aria-label="Scroll to About">
      <span class="mouse"><span class="wheel"></span></span>
    </a>
  </section>
</template>

<script setup lang="ts">
const { data: hero } = await useHero()

const parts = computed(() => (hero.value?.title ?? '').split(' · '))
const role = computed(() => parts.value[0] ?? '')
const affiliation = computed(() => parts.value[1] ?? '')

const icons: Record<string, string> = {
  GitHub: 'ph:github-logo-fill',
  LinkedIn: 'ph:linkedin-logo-fill',
  Email: 'ph:envelope-simple-fill',
  Certificates: 'ph:certificate-fill',
}
const iconFor = (label: string) => icons[label] ?? 'ph:link-bold'
</script>

<style scoped>
.hero {
  position: relative;
  min-height: calc(100vh - 3.6rem);
  display: flex;
  align-items: center;
  padding: 3rem 0 6rem;
}

.hero-grid {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1.1fr);
  align-items: center;
  gap: 3rem;
}

.photo-wrap {
  justify-self: center;
  width: min(420px, 78vw);
  aspect-ratio: 1;
  border-radius: 50%;
  background: linear-gradient(160deg, var(--cyan-pale), var(--cyan));
  box-shadow: 14px 14px 0 var(--accent);
  overflow: hidden;
}

.hero-photo {
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: 50% 8%;
  transform: scale(1.18) translateY(6%);
}

.hero-text {
  text-align: center;
}

.hello {
  font-size: 0.95rem;
  font-weight: 500;
  color: var(--ink-soft);
}

h1 {
  font-size: clamp(2.4rem, 5.2vw, 3.8rem);
  margin: 0.2rem 0 0.4rem;
}

.role {
  font-size: clamp(1.1rem, 2.2vw, 1.5rem);
  font-weight: 600;
  color: var(--teal);
}

.affiliation {
  font-size: 0.95rem;
  color: var(--ink-soft);
}

.tagline {
  max-width: 34rem;
  margin: 1rem auto 0;
  font-size: 0.92rem;
  color: var(--ink-soft);
}

.actions {
  display: flex;
  justify-content: center;
  flex-wrap: wrap;
  gap: 0.8rem;
  margin-top: 1.6rem;
}

.socials {
  list-style: none;
  padding: 0;
  display: flex;
  justify-content: center;
  gap: 0.8rem;
  margin-top: 1.4rem;
}

.socials a {
  display: grid;
  place-items: center;
  width: 2.6rem;
  height: 2.6rem;
  border-radius: 50%;
  background: var(--teal-deep);
  color: var(--white);
  transition: transform 0.2s ease, background-color 0.2s ease, color 0.2s ease;
}

.socials a:hover {
  background: var(--accent);
  color: var(--white);
  transform: translateY(-3px);
}

.scroll-hint {
  position: absolute;
  left: 50%;
  bottom: 1.6rem;
  transform: translateX(-50%);
}

.mouse {
  display: block;
  width: 1.7rem;
  height: 2.7rem;
  border: 2px solid var(--ink);
  border-radius: 99px;
  position: relative;
}

.wheel {
  position: absolute;
  left: 50%;
  top: 0.5rem;
  width: 0.28rem;
  height: 0.55rem;
  margin-left: -0.14rem;
  border-radius: 99px;
  background: var(--accent);
  animation: wheel 1.8s ease-in-out infinite;
}

@keyframes wheel {
  0% { transform: translateY(0); opacity: 1; }
  70% { transform: translateY(0.9rem); opacity: 0; }
  100% { transform: translateY(0); opacity: 0; }
}

@media (max-width: 820px) {
  .hero { padding: 2rem 0 5.5rem; }
  .hero-grid { grid-template-columns: 1fr; gap: 2.2rem; }
  .photo-wrap { box-shadow: 10px 10px 0 var(--accent); }
}
</style>
