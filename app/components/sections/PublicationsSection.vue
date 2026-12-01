<template>
  <section id="publications" class="section">
    <div class="container section-grid">
      <h2 class="section-title">Publications</h2>
      <ol class="pub-list">
        <li v-for="(pub, i) in publications" :key="i" class="pub">
          <p class="year">{{ pub.year }}</p>
          <div>
            <p class="label" :class="{ pending: isPending(pub.type) }">{{ pub.type }}</p>
            <h3>{{ pub.title }}</h3>
            <p class="venue">{{ pub.venue }}</p>
            <p v-if="pub.context" class="context">{{ pub.context }}</p>
            <a v-if="pub.link" :href="pub.link" target="_blank" rel="noopener noreferrer" class="btn btn--ghost btn--small">{{ linkLabel(pub.link) }}</a>
          </div>
        </li>
      </ol>
    </div>
  </section>
</template>

<script setup lang="ts">
const { data: publications } = await usePublications()

const isPending = (type: string) => /Accepted|Under Review/.test(type)

const linkLabel = (url: string) => {
  if (url.includes('doi.org')) return 'Open the DOI'
  if (url.includes('ieeexplore')) return 'Open on IEEE Xplore'
  if (url.includes('zenodo')) return 'Open on Zenodo'
  if (url.includes('ssrn')) return 'Open on SSRN'
  return 'Open the link'
}
</script>

<style scoped>
.pub-list {
  list-style: none;
  padding: 0;
}

.pub {
  display: grid;
  grid-template-columns: 4.5rem minmax(0, 1fr);
  gap: 1.2rem;
  padding: 1.6rem 0;
  border-top: 1px solid var(--black);
}

.pub:first-child {
  padding-top: 0;
  border-top: none;
}

.year {
  font-size: 1.5rem;
  font-weight: 700;
  line-height: 1.2;
}

.label.pending {
  color: var(--accent);
}

h3 {
  font-size: 1.05rem;
  line-height: 1.35;
  margin-top: 0.2rem;
}

.venue {
  font-size: 0.9rem;
  font-weight: 500;
  color: var(--teal-dark);
  margin-top: 0.3rem;
}

.context {
  font-size: 0.9rem;
  color: var(--ink-soft);
  margin-top: 0.5rem;
}

.btn--small {
  margin-top: 0.9rem;
  padding: 0.45rem 1rem;
  font-size: 0.8rem;
}

@media (max-width: 640px) {
  .pub { grid-template-columns: 1fr; gap: 0.3rem; }
}
</style>
