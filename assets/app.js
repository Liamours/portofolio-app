// Shows the GPUI version once its first frame is drawn. The HTML page stays
// underneath for screen readers, search engines and browsers without WebGPU or
// WebGL2, and it returns when the reader presses Tab or searches the page.
const root = document.documentElement
const path = () => location.pathname.replace(/\/?$/, '/')
let app
let closed = false

function sectionInView() {
  const target = location.hash.length > 1 && document.getElementById(location.hash.slice(1))
  const seen = target || (scrollY > 200 && document.elementFromPoint(innerWidth / 2, innerHeight / 2))
  return (seen && seen.closest('section, footer')?.id) || ''
}

function showHtml() {
  if (closed) return
  closed = true
  root.classList.remove('gpui')
  if (app && path() !== startPath) location.reload()
}

globalThis.portfolio = {
  origin: () => location.origin,
  open(url) {
    const link = document.createElement('a')
    link.href = url
    if (url.endsWith('/portfolio.pdf')) link.download = 'M-Rifqi-Dzaky-Azhad-Portfolio.pdf'
    else if (!url.startsWith('mailto:')) Object.assign(link, { target: '_blank', rel: 'noopener' })
    link.click()
  },
  visit(url, title) {
    if (url !== path()) history.pushState(null, '', url)
    document.title = title
  },
  ready() {
    if (closed) return
    document.querySelectorAll('body > canvas, body > input').forEach(e => e.setAttribute('aria-hidden', 'true'))
    root.classList.add('gpui')
  },
}

const startPath = path()
addEventListener('popstate', () => { if (!closed) app?.navigate(path()); else location.reload() })
addEventListener('keydown', event => {
  const find = (event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'f'
  if (!root.classList.contains('gpui') || (event.key !== 'Tab' && !find)) return
  event.stopImmediatePropagation()
  document.activeElement?.blur()
  showHtml()
  if (!find) {
    event.preventDefault()
    document.querySelector('.skip').focus()
  }
}, true)

// GPUI reads keys through a hidden input. On a phone it would open the keyboard.
if (matchMedia('(hover: none) and (pointer: coarse)').matches) {
  new MutationObserver(() => document.querySelectorAll('body > input').forEach(input => {
    input.readOnly = true
    input.inputMode = 'none'
  })).observe(document.body, { childList: true })
}

const drawable = navigator.gpu || document.createElement('canvas').getContext('webgl2')
if (drawable && !navigator.connection?.saveData) {
  try {
    app = await import('/assets/gpui/portfolio_web.js')
    await app.default()
    app.run(startPath, sectionInView())
  } catch (error) {
    console.warn('The HTML version stays open because GPUI did not start.', error)
    showHtml()
  }
}
