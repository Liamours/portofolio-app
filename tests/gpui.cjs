// Checks the GPUI version in a browser: it starts, navigates and gives way to the HTML page.
const { chromium } = require('playwright'), assert = require('node:assert/strict')
const base = 'http://127.0.0.1:4167'
const drawn = page => page.evaluate(() => document.documentElement.classList.contains('gpui'))
;(async () => {
  const b = await chromium.launch({ executablePath: process.env.CHROMIUM, args: ['--no-sandbox', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] })
  try {
    const open = async (path, options = {}) => {
      const page = await b.newPage({ viewport: { width: 1440, height: 900 }, ...options })
      page.on('pageerror', error => { throw error })
      await page.goto(base + path)
      await page.waitForFunction(() => document.documentElement.classList.contains('gpui'), null, { timeout: 30000 })
      await page.waitForTimeout(500)
      return page
    }
    const shot = page => page.screenshot()
    const checks = {
      async 'menu, card, back button'() {
        const p = await open('/'), top = await shot(p)
        await p.mouse.click(868, 38)
        await p.waitForTimeout(700)
        assert.notDeepEqual(await shot(p), top, 'the Work link scrolls')
        await p.mouse.click(400, 330)
        await p.waitForURL('**/projects/*/', { timeout: 5000 })
        assert.match(await p.title(), /^(?!M\. Rifqi).+ \| M\. Rifqi Dzaky Azhad$/)
        await p.goBack()
        await p.waitForTimeout(700)
        assert.equal(new URL(p.url()).pathname, '/')
        assert.deepEqual(await shot(p), top, 'back returns to the top of the homepage')
      },
      async 'keyboard scroll, then Tab shows the HTML page'() {
        const p = await open('/'), top = await shot(p)
        await p.keyboard.press('PageDown')
        await p.waitForTimeout(500)
        assert.notDeepEqual(await shot(p), top, 'Page Down scrolls')
        await p.keyboard.press('Tab')
        assert.equal(await drawn(p), false)
        assert.equal(await p.evaluate(() => document.activeElement.textContent), 'Skip to content')
      },
      async 'every project page draws without errors'() {
        const ids = require('node:fs').readdirSync('dist/projects')
        const visit = async id => {
          const p = await open(`/projects/${id}/`)
          await p.close()
        }
        while (ids.length) await Promise.all(ids.splice(0, 4).map(visit))
      },
      async 'touch scroll keeps the phone keyboard closed'() {
        const p = await open('/', { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true })
        assert.equal(await p.evaluate(() => [...document.querySelectorAll('body > input')].every(i => i.readOnly)), true)
        const top = await shot(p), cdp = await p.context().newCDPSession(p)
        const touch = (type, y) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: y ? [{ x: 200, y }] : [] })
        await touch('touchStart', 700)
        for (let y = 660; y >= 200; y -= 40) await touch('touchMove', y)
        await touch('touchEnd')
        await p.waitForTimeout(900)
        assert.notDeepEqual(await shot(p), top)
      },
      async 'a page without WebGL2 keeps the HTML version'() {
        const p = await b.newPage()
        await p.addInitScript(() => {
          Object.defineProperty(navigator, 'gpu', { value: undefined })
          HTMLCanvasElement.prototype.getContext = () => null
        })
        await p.goto(base)
        await p.waitForTimeout(1500)
        assert.equal(await drawn(p), false)
        assert.equal(await p.locator('h1').isVisible(), true)
      },
    }
    const results = await Promise.allSettled(Object.values(checks).map(check => check()))
    results.forEach((r, i) => console.log(r.status === 'fulfilled' ? 'pass' : 'FAIL', Object.keys(checks)[i], r.reason?.message?.slice(0, 300) ?? ''))
    process.exitCode = results.some(r => r.status === 'rejected') ? 1 : 0
  } finally { await b.close() }
})()
