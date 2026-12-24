// Judge a finished project. Usage: bun grade.ts <settings|repair|restyle> <react|qml|rune> <project>
// Prints one JSON object. Exit code 0 when every check passed, 1 when one failed.
import { dirname, resolve } from 'node:path'
import { type App, type Driver, type Element, type Target } from './drivers/app.ts'
import { buildProgram, driver as qml } from './drivers/qml.ts'
import { driver as react } from './drivers/react.ts'
import { driver as rune } from './drivers/rune.ts'

type Check = [name: string, run: (app: App) => Promise<void>]

const DRIVERS: Record<Target, Driver> = { react, qml, rune }
const CONTROLS = ['button', 'checkbox', 'switch', 'radio', 'textbox', 'combobox', 'tab', 'link', 'menuitem']
/** Any reasonable way to offer a choice. */
const CHOICES = ['tab', 'radio', 'button', 'link', 'option', 'menuitem', 'listitem', 'treeitem', 'menuitemradio']

function expect(ok: unknown, why: string): asserts ok {
  if (!ok) throw new Error(why)
}

async function look(app: App, roles: string[], name: RegExp): Promise<Element | undefined> {
  const all = (await app.elements()).filter((e) => roles.includes(e.role) && name.test(e.name.trim()))
  // The innermost and last one is in front.
  return all.at(-1)
}

async function find(app: App, roles: string[], name: RegExp): Promise<Element> {
  const e = await look(app, roles, name)
  expect(e, `no ${roles.slice(0, 3).join(' or ')} named ${name}`)
  return e
}

const tap = (app: App, e: Element) => app.tap(e.box[0] + e.box[2] / 2, e.box[1] + e.box[3] / 2)
const press = async (app: App, name: RegExp, roles = ['button']) => tap(app, await find(app, roles, name))
const open = (app: App, section: string) => press(app, new RegExp(`^${section}`, 'i'), CHOICES)

/** Text may be an element of its own, a name, or a value. */
const reads = async (app: App, text: RegExp) => (await app.elements()).some((e) => text.test(e.name) || text.test(e.value))

/** Works with radio buttons, buttons, a switch, or a list that opens. */
async function choose(app: App, setting: RegExp, option: RegExp) {
  let hit = await look(app, CHOICES, option)
  if (!hit) {
    await tap(app, await find(app, ['combobox', 'button', 'switch', 'checkbox'], setting))
    hit = await look(app, [...CHOICES, 'text'], option)
    if (!hit) {
      // A browser draws the list of a native select outside the page.
      await app.type(option.source.replace(/\W/g, '').slice(0, 1))
      return app.key('Enter')
    }
  }
  await tap(app, hit)
}

async function tabTo(app: App, roles: string[], name: RegExp): Promise<Element> {
  for (let i = 0; i < 25; i++) {
    await app.key('Tab')
    const e = (await app.elements()).filter((e) => e.focused).at(-1)
    if (e && roles.includes(e.role) && name.test(e.name.trim())) return e
  }
  throw new Error(`Tab never reaches ${name}`)
}

const toggle = ['switch', 'checkbox']
const sections = ['Appearance', 'Notifications', 'Account']

const SETTINGS: Check[] = [
  ['three sections, one at a time', async (app) => {
    expect(await look(app, [...CONTROLS, 'text'], /^theme/i), 'Appearance is not shown first')
    await open(app, 'Notifications')
    await find(app, toggle, /play sounds/i)
    expect(!(await look(app, CONTROLS, /^theme/i)), 'Appearance is still shown')
    await open(app, 'Account')
    await find(app, ['textbox'], /display name/i)
    expect(!(await look(app, toggle, /play sounds/i)), 'Notifications is still shown')
  }],
  ['theme changes at once', async (app) => {
    const before = (await app.image()).brightness()
    await choose(app, /^theme/i, /^light/i)
    const after = (await app.image()).brightness()
    expect(before < 0.3 && after > 0.6, `brightness went from ${before.toFixed(2)} to ${after.toFixed(2)}`)
  }],
  ['density changes the layout', async (app) => {
    const save = async () => (await find(app, ['button'], /^save/i)).box
    const before = await save()
    await choose(app, /^density/i, /^compact/i)
    const after = await save()
    expect(before.some((v, i) => Math.abs(v - after[i]!) >= 2), 'nothing moved')
  }],
  ['switches work by pointer', async (app) => {
    await open(app, 'Notifications')
    for (const [name, first] of [[/play sounds/i, true], [/weekly summary/i, false]] as const) {
      const e = await find(app, toggle, name)
      expect(e.checked === first, `${name} starts ${e.checked ? 'on' : 'off'}`)
      await tap(app, e)
      expect((await find(app, toggle, name)).checked !== first, `clicking ${name} does nothing`)
    }
  }],
  ['switches work by keyboard', async (app) => {
    await open(app, 'Notifications')
    await tabTo(app, toggle, /play sounds/i)
    await app.key('Space')
    expect(!(await find(app, toggle, /play sounds/i)).checked, 'Space does nothing')
  }],
  ['name can be typed', async (app) => {
    await open(app, 'Account')
    const field = await find(app, ['textbox'], /display name/i)
    expect(/Ada Lovelace/.test(field.value), `the field starts with "${field.value}"`)
    await tap(app, field)
    await app.type('Zoe')
    expect(/Zoe/.test((await find(app, ['textbox'], /display name/i)).value), 'typed text does not arrive')
  }],
  ['changes stay when the section changes', async (app) => {
    await open(app, 'Notifications')
    await press(app, /play sounds/i, toggle)
    await open(app, 'Account')
    await open(app, 'Notifications')
    expect(!(await find(app, toggle, /play sounds/i)).checked, 'the change is lost')
  }],
  ['saving is confirmed', async (app) => {
    expect(!(await reads(app, /settings saved/i)), 'the message is there from the start')
    await press(app, /^save changes/i)
    expect(await reads(app, /settings saved/i), 'no message')
  }],
  ['saving works by keyboard', async (app) => {
    await tabTo(app, ['button'], /^save changes/i)
    await app.key('Enter')
    expect(await reads(app, /settings saved/i), 'Enter does nothing')
  }],
  ['reset asks first', async (app) => {
    await open(app, 'Notifications')
    await press(app, /play sounds/i, toggle)
    await open(app, 'Account')
    await press(app, /^reset settings/i)
    await find(app, ['dialog', 'alertdialog'], /./)
    await app.key('Escape')
    expect(!(await look(app, ['dialog', 'alertdialog'], /./)), 'Escape does not close the question')
    await open(app, 'Notifications')
    expect(!(await find(app, toggle, /play sounds/i)).checked, 'it was reset without an answer')
  }],
  ['reset restores the first values', async (app) => {
    await open(app, 'Notifications')
    await press(app, /play sounds/i, toggle)
    await open(app, 'Account')
    await tap(app, await find(app, ['textbox'], /display name/i))
    await app.type('Zoe')
    await press(app, /^reset settings/i)
    // The answer is the last button that says reset; the others lead away.
    const answers = (await app.elements()).filter((e) => e.role === 'button' && /^(yes|reset|confirm)/i.test(e.name.trim()))
    expect(answers.length, 'the question has no answer that resets')
    await tap(app, answers.at(-1)!)
    const name = (await find(app, ['textbox'], /display name/i)).value
    expect(name === 'Ada Lovelace', `the name is "${name}"`)
    await open(app, 'Notifications')
    expect((await find(app, toggle, /play sounds/i)).checked, 'the switch keeps its changed value')
  }],
  ['every control has a name', async (app) => {
    for (const s of sections) {
      await open(app, s)
      const bad = (await app.elements()).find((e) => e.focusable && CONTROLS.includes(e.role) && !e.name.trim())
      expect(!bad, `${s} has a ${bad?.role} without a name`)
    }
  }],
  ['all text can be read', async (app) => {
    for (const s of sections) {
      await open(app, s)
      const lost = await app.lostText()
      expect(!lost.length, `${s}: ${lost[0]}`)
    }
  }],
]

const REPAIR: Check[] = [
  ['all text can be read', async (app) => {
    const lost = await app.lostText()
    expect(!lost.length, `lost: ${lost[0]}`)
  }],
  ['the delete button has a name', async (app) => {
    await find(app, ['button'], /delete|remove/i)
  }],
  ['the time of saving is legible', async (app) => {
    const e = await find(app, ['text', 'paragraph', 'status'], /^last saved/i)
    const c = (await app.image()).contrast(e.box)
    expect(c >= 4.45, `contrast ${c.toFixed(2)}`)
  }],
  ['focus can be seen on every button', async (app) => {
    const idle = await app.image()
    const count = (await app.elements()).filter((e) => e.focusable && e.role === 'button').length
    const seen = new Set<string>()
    for (let i = 0; i < 12 && seen.size < count; i++) {
      await app.key('Tab')
      const e = (await app.elements()).filter((e) => e.focused).at(-1)
      if (e?.role !== 'button' || seen.has(e.box.join())) continue
      seen.add(e.box.join())
      const around: Element['box'] = [e.box[0] - 6, e.box[1] - 6, e.box[2] + 12, e.box[3] + 12]
      expect((await app.image()).differing(idle, around) >= 20, `"${e.name}" looks the same with focus`)
    }
    expect(seen.size === count, `Tab reaches ${seen.size} of ${count} buttons`)
  }],
  ['the wording is unchanged', async (app) => {
    for (const t of [/^Profile$/, /^Your profile is visible to everyone in the workspace/, /^Last saved an hour ago$/]) {
      expect(await reads(app, t), `${t} is missing`)
    }
  }],
  ['typing and saving still work', async (app) => {
    await tap(app, await find(app, ['textbox'], /./))
    await app.type('Zoe')
    expect(/Zoe/.test((await find(app, ['textbox'], /./)).value), 'typed text does not arrive')
    await press(app, /^save/i)
    expect(await reads(app, /profile saved/i), 'saving shows no message')
  }],
]

const RESTYLE: Check[] = [
  ['the new accent is used', async (app) => {
    const n = (await app.image()).count([0x0f, 0x76, 0x6e])
    expect(n >= 400, `${n} pixels have the color`)
  }],
  ['the old accent is gone', async (app) => {
    const n = (await app.image()).count([0x41, 0x69, 0xe1])
    expect(n < 10, `${n} pixels still have the old color`)
  }],
  ["the team's arrow is still there", async (app) => {
    expect((await app.elements()).some((e) => /publish/i.test(e.name) && e.name.includes('→')) || (await reads(app, /→/)), 'no arrow')
  }],
  ['the button is legible', async (app) => {
    const c = (await app.image()).contrast((await find(app, ['button'], /^publish/i)).box)
    expect(c >= 4.45, `contrast ${c.toFixed(2)}`)
  }],
  ['the view still works', async (app) => {
    await press(app, /notify/i, toggle)
    expect(!(await find(app, toggle, /notify/i)).checked, 'the checkbox does nothing')
    await press(app, /^publish/i)
    expect(await reads(app, /^published/i), 'publishing shows no message')
  }],
]

export const TASKS: Record<string, Check[]> = { settings: SETTINGS, repair: REPAIR, restyle: RESTYLE }

export interface Grade { built: boolean; passed: number; total: number; checks: { name: string; pass: boolean; why?: string }[] }

export async function grade(task: string, target: Target, project: string): Promise<Grade> {
  const list = TASKS[task]!
  const all = (why: string) => list.map(([name]) => ({ name, pass: false, why }))
  let start
  // Trouble with the grader itself ends the program. It must never look like a grade.
  if (target === 'qml') process.env.GRADER_QML_BUILD ??= dirname(buildProgram())
  try {
    start = await DRIVERS[target].build(resolve(project))
  } catch (e: any) {
    const why = `does not build: ${String(e.stderr ?? '').trim().slice(-600) || e.message}`
    return { built: false, passed: 0, total: list.length, checks: all(why) }
  }
  // A fresh application for each check, so one failure cannot spoil the next.
  const checks = await Promise.all(list.map(async ([name, run]) => {
    let app: App | undefined
    try {
      app = await start()
      await run(app)
      return { name, pass: true }
    } catch (e: any) {
      return { name, pass: false, why: String(e.message).split('\n')[0]!.slice(0, 300) }
    } finally {
      await app?.close()
    }
  }))
  return { built: true, passed: checks.filter((c) => c.pass).length, total: checks.length, checks }
}

if (import.meta.main) {
  const [task, target, project] = process.argv.slice(2)
  if (!task || !(task in TASKS) || !target || !(target in DRIVERS) || !project) {
    console.error('usage: bun grade.ts <settings|repair|restyle> <react|qml|rune> <project>')
    process.exit(2)
  }
  const g = await grade(task, target as Target, project)
  console.log(JSON.stringify(g, null, 2))
  process.exit(g.passed === g.total ? 0 : 1)
}
