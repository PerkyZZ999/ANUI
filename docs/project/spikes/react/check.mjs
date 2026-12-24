import { chromium } from 'playwright'
import AxeBuilder from '@axe-core/playwright'
import { createHash } from 'node:crypto'
import { preview } from 'vite'
const srv = await preview({ preview: { port: 4871, strictPort: true, host: '127.0.0.1' }, logLevel: 'error' })
const b = await chromium.launch({ executablePath: process.env.SPIKE_CHROMIUM })
const out = { chromium: b.version() }
const open = async (qs) => { const c = await b.newContext({ viewport: { width: 640, height: 400 }, deviceScaleFactor: 1, locale: 'en-US', reducedMotion: 'reduce' }); const p = await c.newPage(); await p.goto('http://127.0.0.1:4871/?' + qs); await p.getByRole('button').waitFor(); return p }
const sha = (x) => createHash('sha256').update(x).digest('hex').slice(0, 16)
const overflow = (p) => p.evaluate(() => [...document.querySelectorAll('[data-anui-id]')].flatMap(e => { const q = e.parentElement.closest('[data-anui-id]'); if (!q) return []; const rg = document.createRange(); rg.selectNodeContents(e); const a = rg.getBoundingClientRect(), r = q.getBoundingClientRect(); return a.right > r.right + .5 || a.left < r.left - .5 || a.bottom > r.bottom + .5 || a.top < r.top - .5 ? [{ id: e.dataset.anuiId, in: q.dataset.anuiId, by: a.right - r.right }] : [] }))
const p = await open('theme=dark')
const s1 = await p.screenshot({ path: 'dark.png' }); const s2 = await (await open('theme=dark')).screenshot()
out.deterministic = sha(s1) === sha(s2)
out.tree = await p.locator('body').ariaSnapshotJSON({ boxes: true })
await p.keyboard.press('Tab'); out.focus = await p.evaluate(() => document.activeElement.dataset.anuiId)
await p.keyboard.press('Space'); out.afterKey = await p.getByRole('status').textContent()
const p2 = await open('theme=light'); await p2.getByRole('button', { name: 'Save changes' }).click(); out.afterClick = await p2.getByRole('status').textContent()
out.themeChanges = sha(await p2.screenshot({ path: 'light.png' })) !== sha(s1)
out.cleanOverflow = await overflow(p); const d = await open('defect'); await d.screenshot({ path: 'defect.png' }); out.seededOverflow = await overflow(d)
const ax = await new AxeBuilder({ page: p }).analyze(); out.axe = ax.violations.map(v => [v.id, v.impact])
console.log(JSON.stringify(out, null, 1)); await b.close(); await srv.close(); process.exit(0)
