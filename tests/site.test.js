// Checks the files in dist/ without opening a browser. Run after `npm run build`.
import assert from 'node:assert/strict'
import { existsSync, readFileSync, statSync } from 'node:fs'
import test from 'node:test'

const read = path => readFileSync(path, 'utf8')
const projects = JSON.parse(read('data/projects.json'))
const pages = ['/', ...projects.map(p => `/projects/${p.id}/`)]
const html = Object.fromEntries(pages.map(p => [p, read(`dist${p}index.html`)]))
const fileOf = path => (path.endsWith('/') ? `dist${path}index.html` : `dist${path}`)

test('every page has its own title and its text without JavaScript', () => {
  assert.equal(new Set(pages.map(p => html[p].match(/<title>(.+)<\/title>/)[1])).size, pages.length)
  for (const { id, text } of projects) assert.equal(html[`/projects/${id}/`].match(/class="story".*?<div class="actions"/s)[0].match(/<p/g).length, text.length, id)
})

test('every local link, image and script exists', () => {
  for (const page of pages) {
    for (const [, target] of html[page].matchAll(/(?:href|src)="([/#][^"]*)"/g)) {
      const url = new URL(target, `http://site${page}`)
      assert.ok(existsSync(fileOf(url.pathname)) && statSync(fileOf(url.pathname)).isFile(), `${page} links to ${target}`)
      if (url.hash) assert.match(read(fileOf(url.pathname)), new RegExp(`id="${url.hash.slice(1)}"`), `${page} links to ${target}`)
    }
  }
})
