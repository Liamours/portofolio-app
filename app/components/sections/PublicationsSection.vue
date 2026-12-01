<template>
  <section id="publications" class="section publications">
    <div class="container">
      <h2 class="section-title">Publications</h2>
      <ol class="pub-list">
        <li v-for="(pub, i) in publications" :key="i" class="pub">
          <p class="year">{{ pub.year }}</p>
          <div class="pub-body">
            <p class="tags">
              <span class="chip" :class="{ 'chip--open': isPending(pub.type) }">{{ pub.type }}</span>
            </p>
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
  if (url.includes('doi.org')) return 'DOI'
  if (url.includes('ieeexplore')) return 'IEEE Xplore'
  if (url.includes('zenodo')) return 'Zenodo'
  if (url.includes('ssrn')) return 'SSRN'
  return 'Link'
}
</script>

<style scoped>
.pub-list {
  list-style: none;
  max-width: 900px;
  margin: 0 auto;
  padding: 0;
}

.pub {
  display: grid;
  grid-template-columns: 5.5rem minmax(0, 1fr);
  gap: 1.2rem;
  padding: 1.5rem 0;
  border-top: 1px solid var(--line);
}

.year {
  font-size: 2rem;
  font-weight: 700;
  line-height: 1;
  color: var(--cyan);
  -webkit-text-stroke: 0;
}

.tags {
  margin-bottom: 0.45rem;
}

h3 {
  font-size: 1.05rem;
  line-height: 1.35;
}

.venue {
  font-size: 0.88rem;
  font-weight: 500;
  color: var(--teal);
  margin-top: 0.2rem;
}

.context {
  font-size: 0.88rem;
  color: var(--ink-soft);
  margin-top: 0.5rem;
}

.btn--small {
  margin-top: 0.8rem;
  padding: 0.4rem 1rem;
  font-size: 0.78rem;
}

@media (max-width: 640px) {
  .pub { grid-template-columns: 1fr; gap: 0.4rem; }
  .year { font-size: 1.4rem; }
}
</style>
