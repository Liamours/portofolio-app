// Builds the browser files, then writes every page as HTML so it can be read without JavaScript.
import { mkdir, readFile, rm, writeFile } from 'node:fs/promises'
import { build } from 'vite'

const configFile = 'config/vite.config.js'
await build({ configFile })
await build({ configFile, build: { ssr: 'src/entry-server.js', outDir: 'temp/server', copyPublicDir: false } })

const { paths, render } = await import('../temp/server/entry-server.js')
const template = await readFile('dist/index.html', 'utf8')
const escape = text => text.replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;')

for (const path of paths) {
  const { html, head } = await render(path)
  const title = escape(head.title)
  const description = escape(head.description)
  const tags = `<title>${title}</title>
    <meta name="description" content="${description}">
    <meta property="og:title" content="${title}">
    <meta property="og:description" content="${description}">`
  await mkdir(`dist${path}`, { recursive: true })
  await writeFile(`dist${path}index.html`, template.replace('<!--head-->', () => tags).replace('<!--app-->', () => html))
}
await rm('temp/server', { recursive: true })
console.log(`${paths.length} pages written to dist/`)
