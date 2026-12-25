// Plays one ANUI scenario against a built web application.
// Usage: bun driver.ts <request.json>   writes session.json and images next to it
//        bun driver.ts --browser        prints the browser it would use
import { existsSync } from 'node:fs'
import { extname, join, normalize, sep } from 'node:path'
import AxeBuilder from '@axe-core/playwright'
import { chromium, type Page } from 'playwright'
import { readTree, type Node } from './tree.ts'

type Step =
  | { click: string } | { key: string } | { type: string } | { wait: number }
  | { snapshot: string } | { expect: { id: string } }
interface Request {
  app: string
  out: string
  /** Run axe-core at each snapshot. */
  rules: boolean
  scenario: { fixture?: string; theme: 'dark' | 'light'; viewport: { width: number; height: number }; steps: Step[] }
}

const MIME: Record<string, string> = {
  '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.json': 'application/json', '.svg': 'image/svg+xml',
  '.png': 'image/png', '.ttf': 'font/ttf', '.woff2': 'font/woff2',
}

const arg = process.argv[2]
if (arg === '--browser') {
  const path = chromium.executablePath()
  // The headless shell is a separate download that executablePath() does not report.
  const shell = path.replace(/chromium-(\d+)/, 'chromium_headless_shell-$1')
  const root = shell.slice(0, shell.search(/chromium_headless_shell-\d+/) + (shell.match(/chromium_headless_shell-\d+/)?.[0].length ?? 0))
  if (!existsSync(root)) {
    console.error(`Playwright browser is not installed: ${root}`)
    process.exit(1)
  }
  console.log(root)
  process.exit(0)
}
if (!arg) throw new Error('usage: driver.ts <request.json>')

const request: Request = await Bun.file(arg).json()
const { scenario, out } = request
const ORIGIN = 'http://app.anui.test'
// The keyboard would scroll with an animation that no event reports as finished.
const browser = await chromium.launch({ args: ['--disable-smooth-scrolling'] })
interface Rule { rule: string; element: string; message: string; help: string }
const session: { captures: { step: number; roots: Node[]; rules: Rule[] }[]; stopped?: { step: number; message: string }; environment: Record<string, unknown> } = {
  captures: [],
  environment: { browser: `chromium ${browser.version()}`, renderer: 'software', scale: 1 },
}

try {
  const context = await browser.newContext({
    viewport: scenario.viewport, deviceScaleFactor: 1, locale: 'en-US', timezoneId: 'UTC',
    colorScheme: scenario.theme, reducedMotion: 'reduce',
  })
  // The page can only reach its own build output. Everything else is refused.
  await context.route('**/*', async (route) => {
    const url = new URL(route.request().url())
    const path = normalize(join(request.app, decodeURIComponent(url.pathname === '/' ? '/index.html' : url.pathname)))
    if (url.origin !== ORIGIN || !path.startsWith(request.app + sep) || !existsSync(path)) return route.abort()
    await route.fulfill({ path, contentType: MIME[extname(path)] ?? 'application/octet-stream' })
  })
  const page = await context.newPage()
  const errors: string[] = []
  page.on('pageerror', (e) => errors.push(e.message))
  // The clock keeps running; `wait` moves it ahead at once, so long timeouts cost no time.
  await page.clock.install()
  const started = performance.now()
  await page.goto(`${ORIGIN}/?theme=${scenario.theme}${scenario.fixture ? `&fixture=${scenario.fixture}` : ''}`)
  await page.waitForFunction(() => document.querySelector('[data-anui-id]'), undefined, { timeout: 10_000 }).catch(() => {
    throw new Error(`the application rendered no element with data-anui-id. ${errors.join('; ')}`)
  })
  await page.evaluate(() => document.fonts.ready)
  session.environment.startupMs = Math.round(performance.now() - started)

  for (const [step, action] of scenario.steps.entries()) {
    if ('snapshot' in action || 'expect' in action) {
      const roots = await readTree(page)
      // The rules take long enough for a message to disappear, so the image comes first.
      if ('snapshot' in action) await page.screenshot({ path: join(out, `${action.snapshot}.png`), animations: 'disabled', caret: 'hide' })
      session.captures.push({ step, roots, rules: request.rules && 'snapshot' in action ? await rules(page) : [] })
      continue
    }
    try {
      await perform(page, action)
    } catch (e) {
      session.stopped = { step, message: String(e instanceof Error ? e.message : e).split('\n')[0]! }
      break
    }
    await settle(page)
  }
  if (errors.length) console.error(errors.join('\n'))
  const cdp = await context.newCDPSession(page)
  session.environment.scriptMemoryMb = Math.round(((await cdp.send('Runtime.getHeapUsage')).usedSize / 1024 / 1024) * 10) / 10
} finally {
  await browser.close()
}
await Bun.write(join(out, 'session.json'), JSON.stringify(session))

async function perform(page: Page, action: Exclude<Step, { snapshot: string } | { expect: { id: string } }>) {
  if ('click' in action) {
    const target = page.locator(`[data-anui-id="${CSS_ESCAPE(action.click)}"]`)
    if ((await target.count()) === 0) throw new Error(`cannot click \`${action.click}\`: no such element`)
    // Real pointer events at the center, without Playwright's scroll and enabled checks, so that
    // disabled controls can be tested too.
    const box = await target.first().boundingBox()
    if (!box) throw new Error(`cannot click \`${action.click}\`: it is not visible`)
    const [x, y] = [box.x + box.width / 2, box.y + box.height / 2]
    const { width, height } = page.viewportSize()!
    if (x < 0 || y < 0 || x >= width || y >= height) throw new Error(`cannot click \`${action.click}\`: it is outside the window`)
    await page.mouse.click(x, y)
  } else if ('key' in action) await page.keyboard.press(action.key)
  else if ('type' in action) await page.keyboard.type(action.type)
  else await page.clock.runFor(action.wait)
}

/** Rules of axe-core for WCAG 2 A and AA, one entry per element. */
async function rules(page: Page): Promise<Rule[]> {
  const result = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa']).analyze()
  const out: Rule[] = []
  for (const v of result.violations) {
    for (const n of v.nodes) {
      const element = await page.evaluate((s) => document.querySelector(s)?.closest('[data-anui-id]')?.getAttribute('data-anui-id') ?? s, String(n.target[0]))
      out.push({ rule: v.id, element, message: v.help, help: v.helpUrl })
    }
  }
  return out
}

/** Let React render and finite animations finish. */
async function settle(page: Page) {
  await page.evaluate(async () => {
    const frame = () => new Promise((r) => requestAnimationFrame(r))
    await frame()
    await frame()
    const finite = document.getAnimations().filter((a) => a.effect?.getComputedTiming().endTime !== Infinity)
    await Promise.race([Promise.allSettled(finite.map((a) => a.finished)), new Promise((r) => setTimeout(r, 1000))])
    await frame()
  })
}

function CSS_ESCAPE(s: string) {
  return s.replace(/["\\]/g, '\\$&')
}
