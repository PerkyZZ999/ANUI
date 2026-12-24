// A RUNE application. Its debug build plays a script and reports; there is no live session, so every
// question replays the whole script up to now.
import { execFileSync } from 'node:child_process'
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { type App, type Driver, type Element, Image, SIZE, scratch } from './app.ts'

const ROLES: Record<string, string> = {
  'text-input': 'textbox', 'text-field': 'textbox', 'text-box': 'textbox', 'check-box': 'checkbox', 'combo-box': 'combobox',
  'list-box-option': 'option', 'radio-button': 'radio', 'menu-item': 'menuitem', label: 'text',
}

export const driver: Driver = {
  async build(project) {
    const out = execFileSync('cargo', ['build', '--offline', '--message-format=json'], {
      cwd: project, stdio: ['ignore', 'pipe', 'pipe'], timeout: 900_000, maxBuffer: 1 << 28,
    })
    const programs = out.toString().split('\n').filter(Boolean).map((l) => JSON.parse(l).executable).filter(Boolean)
    if (programs.length !== 1) throw new Error(`expected one program, found ${programs.length}`)
    return async () => new Replay(programs[0])
  },
}

class Replay implements App {
  private events: object[] = []
  private now = 0.5
  private dir = scratch()
  constructor(private program: string) {}

  private play(args: string[]) {
    const script = join(this.dir, 'script.json')
    writeFileSync(script, JSON.stringify(this.events))
    execFileSync(this.program, ['--size', `${SIZE.width}x${SIZE.height}`, '--scale', '1', '--prefer', 'reduce-motion', '--settle', '--script', script, ...args], {
      cwd: this.dir, stdio: ['ignore', 'ignore', 'pipe'], timeout: 60_000,
    })
  }

  private tree(): any {
    const file = join(this.dir, 'tree.json')
    this.play(['--tree', file, '--tree-at', this.now.toFixed(3)])
    const numbered = join(this.dir, 'tree.0.json')
    return JSON.parse(readFileSync(existsSync(numbered) ? numbered : file, 'utf8'))
  }

  private async add(event: object, seconds = 0.35) {
    this.events.push({ t: this.now, ...event })
    this.now += seconds
  }

  async elements() {
    const out: Element[] = []
    const visit = (n: any) => {
      const is = (s: string) => n.states?.includes(s) ?? false
      out.push({
        role: ROLES[n.role] ?? n.role, name: n.name ?? '', value: n.value ?? '', checked: is('checked') || is('pressed'),
        focused: is('focused'), focusable: (n.actions?.includes('focus') ?? false) && !is('disabled'), box: n.bounds,
      })
      n.children?.forEach(visit)
    }
    const tree = this.tree()
    visit(tree.accessibility)
    // What a person reads can differ from what assistive technology hears.
    for (const e of tree.elements) {
      if (e.text) out.push({ role: 'text', name: e.text, value: '', checked: false, focused: false, focusable: false, box: e.rect })
    }
    return out
  }
  tap = (x: number, y: number) => this.add({ type: 'tap', x, y })
  key = (name: string) => this.add({ type: 'key', name: name === 'Space' ? ' ' : name })
  type = (text: string) => this.add({ type: 'type', text, every: 0.01 }, 0.35 + text.length * 0.01)
  wait = async (ms: number) => void (this.now += ms / 1000)
  async image() {
    const file = join(this.dir, 'shot.png')
    this.play(['--at', this.now.toFixed(3), '--snap', file])
    return Image.decode(readFileSync(file))
  }
  async lostText() {
    const t = this.tree()
    const cut = t.elements.filter((e: any) => e.text && (e.textCut || e.rect[0] < -1 || e.rect[0] + e.rect[2] > SIZE.width + 1)).map((e: any) => e.text)
    return [...cut, ...t.warnings.filter((w: string) => w.endsWith('past its box'))]
  }
  async close() {}
}
