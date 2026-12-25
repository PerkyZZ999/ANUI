// Any web project with a `build` script that writes `dist/`.
import { execFileSync } from 'node:child_process'
import { existsSync, readFileSync } from 'node:fs'
import { extname, join, normalize } from 'node:path'
import { chromium } from 'playwright'
import { type App, type Driver, type Element, Image, SIZE } from './app.ts'

const MIME: Record<string, string> = {
  '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml', '.woff2': 'font/woff2',
}

export const driver: Driver = {
  async build(project) {
    execFileSync('bun', ['run', 'build'], { cwd: project, stdio: ['ignore', 'ignore', 'pipe'], timeout: 300_000 })
    const dist = join(project, 'dist')
    if (!existsSync(join(dist, 'index.html'))) throw new Error('the build wrote no dist/index.html')
    return () => start(dist)
  },
}

async function start(dist: string): Promise<App> {
  const browser = await chromium.launch()
  const context = await browser.newContext({ viewport: SIZE, reducedMotion: 'reduce' })
  await context.route('**', async (route) => {
    const url = new URL(route.request().url())
    const path = normalize(join(dist, url.pathname === '/' ? 'index.html' : decodeURIComponent(url.pathname)))
    if (url.host !== 'app.test' || !path.startsWith(dist) || !existsSync(path)) return route.abort()
    await route.fulfill({ body: readFileSync(path), contentType: MIME[extname(path)] ?? 'application/octet-stream' })
  })
  const page = await context.newPage()
  await page.goto('http://app.test/')
  await page.waitForTimeout(300)
  const cdp = await context.newCDPSession(page)
  const settle = () => page.waitForTimeout(150)

  return {
    async elements() {
      const { nodes } = await cdp.send('Accessibility.getFullAXTree')
      const out: Element[] = []
      for (const n of nodes) {
        if (n.ignored || !n.backendDOMNodeId) continue
        const quads = await cdp.send('DOM.getContentQuads', { backendNodeId: n.backendDOMNodeId }).catch(() => null)
        const q = quads?.quads[0]
        if (!q) continue
        const [xs, ys] = [q.filter((_, i) => i % 2 === 0), q.filter((_, i) => i % 2 === 1)]
        const box: Element['box'] = [Math.min(...xs), Math.min(...ys), Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys)]
        const has = (name: string) => n.properties?.find((p) => p.name === name)?.value.value
        const role = String(n.role?.value ?? '')
        out.push({
          role: role === 'StaticText' ? 'text' : role.toLowerCase(),
          name: String(n.name?.value ?? ''),
          value: String(n.value?.value ?? ''),
          checked: String(has('checked')) === 'true' || has('pressed') === 'true',
          focused: has('focused') === true,
          focusable: has('focusable') === true && has('disabled') !== true,
          box,
        })
      }
      return out
    },
    async tap(x, y) {
      await page.mouse.click(x, y)
      await settle()
    },
    async key(name) {
      await page.keyboard.press(name)
      await settle()
    },
    async type(text) {
      await page.keyboard.type(text)
      await settle()
    },
    wait: (ms) => page.waitForTimeout(ms),
    image: async () => Image.decode(await page.screenshot()),
    lostText: (down = false) =>
      page.evaluate((down) => {
        const out: string[] = []
        const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT)
        while (walker.nextNode()) {
          const text = walker.currentNode.textContent!.trim()
          const parent = walker.currentNode.parentElement!
          const range = document.createRange()
          range.selectNodeContents(walker.currentNode)
          const r = range.getBoundingClientRect()
          // Text for screen readers only is one pixel large.
          if (!text || r.width < 2 || !parent.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue
          let lost = r.left < -1 || r.right > innerWidth + 1
          for (let e: HTMLElement | null = parent; e && !lost; e = e.parentElement) {
            const b = e.getBoundingClientRect()
            if (b.width <= 1) { lost = false; break }
            if (['hidden', 'clip'].includes(getComputedStyle(e).overflowX)) lost = r.right > b.right + 1 || r.left < b.left - 1
          }
          // Up and down, a person can scroll, but not in what only hides the rest.
          for (let e: HTMLElement | null = parent; down && e && !lost; e = e.parentElement) {
            const [b, style] = [e.getBoundingClientRect(), getComputedStyle(e)]
            if (['auto', 'scroll'].includes(style.overflowY)) break
            if (['hidden', 'clip'].includes(style.overflowY)) lost = r.bottom > b.bottom + 1 || r.top < b.top - 1
            if (style.position === 'fixed') {
              lost ||= r.bottom > innerHeight + 1 || r.top < -1
              break
            }
          }
          if (lost) out.push(text)
        }
        return out
      }, down),
    close: () => browser.close(),
  }
}
