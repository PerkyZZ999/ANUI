// Builds ANUI's normalized tree from the page. Structure, geometry and color come from the DOM;
// roles, names and states come from Chromium's own accessibility tree.
import type { Page } from 'playwright'

export interface Node {
  id: string; role: string; name: string; text?: string; value?: string
  bounds: number[]; ink?: number[]; states: string[]
  visible: boolean; focusable: boolean; focused: boolean; clips: boolean; scrolls: boolean; scrollArea?: number[]; truncated: boolean
  color?: string; background?: string; fontSize?: number; children: Node[]
}
interface Ax {
  ignored: boolean; backendDOMNodeId?: number; role?: { value: string }; name?: { value: string }
  value?: { value: string | number | boolean }; properties?: { name: string; value: { value: unknown } }[]
}
interface Dom { backendNodeId: number; attributes?: string[]; children?: Dom[]; shadowRoots?: Dom[] }

const STATES = ['checked', 'disabled', 'expanded', 'selected', 'readonly', 'modal'] as const

export async function readTree(page: Page): Promise<Node[]> {
  const roots = await page.evaluate(walk)
  const cdp = await page.context().newCDPSession(page)
  try {
    const ids = new Map<number, string>()
    const visit = (n: Dom) => {
      const a = n.attributes ?? []
      for (let i = 0; i < a.length; i += 2) if (a[i] === 'data-anui-id') ids.set(n.backendNodeId, a[i + 1]!)
      n.children?.forEach(visit)
      n.shadowRoots?.forEach(visit)
    }
    visit((await cdp.send('DOM.getDocument', { depth: -1, pierce: true })).root)
    const ax = new Map<string, Ax>()
    for (const n of (await cdp.send('Accessibility.getFullAXTree')).nodes as Ax[]) {
      const id = ids.get(n.backendDOMNodeId ?? -1)
      if (id !== undefined && !ax.has(id)) ax.set(id, n)
    }
    const merge = (n: Node) => {
      const a = ax.get(n.id)
      if (a && !a.ignored) {
        const role = a.role?.value ?? 'none'
        n.role = ROLES[role] ?? role.toLowerCase()
        n.name = a.name?.value ?? ''
        if (a.value?.value !== undefined && a.value.value !== '') n.value = String(a.value.value)
        for (const p of a.properties ?? []) {
          const on = p.value.value === true || p.value.value === 'true'
          if (on && (STATES as readonly string[]).includes(p.name)) n.states.push(p.name)
          if (p.name === 'invalid' && p.value.value !== 'false') n.states.push('invalid')
        }
        n.states.sort()
      }
      n.children.forEach(merge)
    }
    roots.forEach(merge)
    return roots
  } finally {
    await cdp.detach()
  }
}

// Chromium's internal names for things ARIA calls something else.
const ROLES: Record<string, string> = {
  StaticText: 'text', generic: 'none', GenericContainer: 'none', LabelText: 'label', Splitter: 'separator', Pane: 'none', image: 'img',
}

/** Runs in the page. Text belongs to the nearest ancestor that has an ID. */
function walk(): Node[] {
  const round = (n: number) => Math.round(n * 100) / 100
  const canvas = document.createElement('canvas').getContext('2d', { willReadFrequently: true })!
  const hex = (css: string) => {
    canvas.clearRect(0, 0, 1, 1)
    canvas.fillStyle = css
    canvas.fillRect(0, 0, 1, 1)
    return '#' + [...canvas.getImageData(0, 0, 1, 1).data].map((v) => v.toString(16).padStart(2, '0')).join('')
  }
  const roots: Node[] = []
  // The page itself may scroll. Its overflow is that of `html`, or of `body` if `html` sets none.
  const page = document.documentElement
  const set = [page, document.body].map((e) => getComputedStyle(e).overflowY).find((o) => o !== 'visible')
  const pageScrolls = !/hidden|clip/.test(set ?? '') && page.scrollHeight > innerHeight
  const viewOf = (a: Element) => (a === page ? new DOMRect(0, 0, innerWidth, innerHeight) : a.getBoundingClientRect())
  // An open modal dialog is always in the tree, because it decides what can be used. Libraries that
  // do not say `aria-modal` hide the rest of the page from assistive technology instead.
  const blocks = (el: Element) =>
    el.matches('dialog:modal') || (el.matches('[role=dialog], [role=alertdialog]') && el.checkVisibility({ visibilityProperty: true }) &&
      (el.getAttribute('aria-modal') === 'true' ||
        [...document.querySelectorAll('[inert], [aria-hidden=true]')].some((h) => !h.contains(el) && h.querySelector('[data-anui-id]'))))
  // `area` is the closest scrolling element without an ID between `el` and its owner.
  const visit = (el: Element, owner?: Node, area?: Element) => {
    const style = getComputedStyle(el)
    // Closed popups may stay in the DOM without being rendered. They do not exist for a person.
    if (style.display === 'none') return
    const known = el.getAttribute('data-anui-id')
    const nameless = known === null && blocks(el)
    // The same words as `NAMELESS_DIALOG` in contract.rs.
    const id = nameless ? '(dialog without an ID)' : known
    const html = el as HTMLElement
    // What is positioned against something further out does not scroll along.
    if (/absolute|fixed/.test(style.position) && !area?.contains(html.offsetParent)) area = undefined
    const view = area && viewOf(area)
    const scrolls = /auto|scroll/.test(style.overflowY)
    const fill = hex(style.backgroundColor)
    if (id !== null) {
      let r = el.getBoundingClientRect()
      // A dialog may be an empty box around parts that are placed on the window.
      if (nameless && !(r.width && r.height)) r = viewOf(page)
      const clips = style.overflowX !== 'visible' || style.overflowY !== 'visible'
      const node: Node = {
        id, role: nameless ? 'dialog' : 'none', name: '', states: nameless ? ['modal'] : [], bounds: [r.x, r.y, r.width, r.height].map(round),
        visible: el.checkVisibility({ opacityProperty: true, visibilityProperty: true }) && r.width > 0 && r.height > 0,
        focusable: html.tabIndex >= 0 && !el.matches(':disabled'),
        focused: document.activeElement === el,
        clips, scrolls, scrollArea: view && [view.x, view.y, view.width, view.height].map(round), truncated: false, children: [],
      }
      ;(owner?.children ?? roots).push(node)
      owner = node
      area = undefined
    } else if (scrolls && el !== document.body) area = el
    if (owner && !owner.background && !fill.endsWith('00')) {
      // An inner shape, such as the box of a checkbox, is not what the text stands on.
      const r = el.getBoundingClientRect()
      if (r.width * r.height >= 0.8 * owner.bounds[2]! * owner.bounds[3]!) owner.background = fill
    }
    for (const child of el.childNodes) {
      if (child instanceof Element) visit(child, owner, area)
      else if (child instanceof Text && child.data.trim() && owner && style.visibility !== 'hidden') {
        const range = document.createRange()
        range.selectNodeContents(child)
        const r = range.getBoundingClientRect()
        if (r.width === 0) continue
        owner.text = owner.text ? `${owner.text} ${child.data.trim()}` : child.data.trim()
        owner.color = hex(style.color)
        owner.fontSize = parseFloat(style.fontSize)
        owner.truncated ||= style.overflowX !== 'visible' && html.scrollWidth > html.clientWidth
        // Lines that are scrolled out of sight are not painted.
        const seen = area ? viewOf(area) : r
        const from = Math.max(r.top, seen.top), to = Math.min(r.bottom, seen.bottom)
        if (from >= to) continue
        const [x, y, w, h] = owner.ink ?? [r.x, from, r.width, to - from]
        const left = Math.min(x!, r.x), top = Math.min(y!, from)
        owner.ink = [left, top, Math.max(x! + w!, r.right) - left, Math.max(y! + h!, to) - top].map(round)
      }
    }
  }
  visit(document.body, undefined, pageScrolls ? page : undefined)
  return roots
}
