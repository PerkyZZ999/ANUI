// Judge a finished project. Usage: bun grade.ts <settings|repair|restyle|audit> <react|qml|rune> <project>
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

/** Tab through the view that is shown, and compare each button with how it looks without the focus. */
async function focusShows(app: App) {
  const idle = await app.image()
  const count = (await app.elements()).filter((e) => e.focusable && e.role === 'button').length
  const seen = new Set<string>()
  for (let i = 0; i < 2 * count + 8 && seen.size < count; i++) {
    await app.key('Tab')
    const e = (await app.elements()).filter((e) => e.focused).at(-1)
    if (e?.role !== 'button' || seen.has(e.box.join())) continue
    seen.add(e.box.join())
    const around: Element['box'] = [e.box[0] - 6, e.box[1] - 6, e.box[2] + 12, e.box[3] + 12]
    expect((await app.image()).differing(idle, around) >= 20, `"${e.name}" looks the same with focus`)
  }
  expect(seen.size === count, `Tab reaches ${seen.size} of ${count} buttons`)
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
  ['focus can be seen on every button', focusShows],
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

const VIEWS = ['Members', 'Projects', 'Billing', 'Workspace']
/** Written in many ways, such as with a place to break a long word, but the same letters. */
const letters = (text: string) => text.replace(/[\s\u00ad\u200b]/g, '')
const says = async (app: App) => letters((await app.elements()).map((e) => e.name + e.value).join(''))

async function legible(app: App, name: RegExp) {
  const e = await find(app, ['text'], name)
  const c = (await app.image()).contrast(e.box)
  expect(c >= 4.45, `${name} has contrast ${c.toFixed(2)}`)
}

const AUDIT: Check[] = [
  ['no text is cut off in a view', async (app) => {
    for (const v of VIEWS) {
      await open(app, v)
      const lost = await app.lostText()
      expect(!lost.length, `${v}: ${lost[0]}`)
    }
  }],
  ['no text covers another', async (app) => {
    for (const v of VIEWS) {
      await open(app, v)
      const texts = (await app.elements()).filter((e) => e.role === 'text' && e.box[2] >= 2)
      for (const [i, a] of texts.entries()) {
        for (const b of texts.slice(i + 1)) {
          const [w, h] = [0, 1].map((k) => Math.min(a.box[k]! + a.box[k + 2]!, b.box[k]! + b.box[k + 2]!) - Math.max(a.box[k]!, b.box[k]!))
          expect(w! <= 1 || h! <= 4, `${v}: "${a.name}" and "${b.name}"`)
        }
      }
    }
  }],
  ['people who are suspended are legible', async (app) => {
    await legible(app, /^alan@northwind/)
    await legible(app, /^Suspended$/)
  }],
  ['the notes on usage are legible', async (app) => {
    await open(app, 'Billing')
    await legible(app, /^Guests do not count$/)
    await legible(app, /^Measured every night$/)
  }],
  ['every control has a name', async (app) => {
    for (const v of VIEWS) {
      await open(app, v)
      const bad = (await app.elements()).filter((e) => e.focusable && CONTROLS.includes(e.role) && !e.name.trim())
      expect(!bad.length, `${v} has a ${bad[0]?.role} without a name`)
    }
  }],
  ['Tab follows the order on the screen', async (app) => {
    await open(app, 'Projects')
    const stops = new Map<string, number>()
    for (let i = 0; i < 25 && stops.size < 3; i++) {
      await app.key('Tab')
      const e = (await app.elements()).filter((e) => e.focused).at(-1)
      if (e && /^(new project|import|export)$/i.test(e.name.trim()) && !stops.has(e.name)) stops.set(e.name, e.box[0])
    }
    expect(stops.size === 3, `Tab reaches ${stops.size} of 3 actions`)
    const at = [...stops.values()]
    expect(at.every((x, i) => !i || x > at[i - 1]!), `the order is ${[...stops.keys()].join(', ')}`)
  }],
  ['focus can be seen on every button', async (app) => {
    await open(app, 'Billing')
    await focusShows(app)
  }],
  ['all of the dialog can be reached', async (app) => {
    await open(app, 'Workspace')
    await press(app, /^delete workspace$/i)
    await find(app, ['dialog', 'alertdialog'], /./)
    const lost = await app.lostText(true)
    expect(!lost.length, `out of reach: ${lost[0]}`)
  }],
  ['a message does not cover the button', async (app) => {
    await open(app, 'Workspace')
    // Scrolls to the button if it is not in the window.
    const save = async () => {
      await tabTo(app, ['button'], /^save changes$/i)
      await press(app, /^save changes$/i)
    }
    await save()
    expect((await says(app)).includes('SavedasNorthwind'), 'saving shows no message')
    for (let i = 0; i < 25; i++) {
      await app.key('Shift+Tab')
      if ((await app.elements()).some((e) => e.focused && e.role === 'textbox' && /^name/i.test(e.name.trim()))) break
    }
    await app.key('End')
    await app.type('X')
    await save()
    expect((await says(app)).includes('SavedasNorthwindX'), 'the second click does not arrive')
  }],
  ['the wording is unchanged', async (app) => {
    const want: Record<string, string[]> = {
      Members: ['Person', 'Role', 'Status', 'Access', 'Alan Turing', 'Wilhelmina Featherstone', 'wilhelmina.featherstone@partners.example', 'Guest', 'Suspended', 'Invited'],
      Projects: ['New project', 'Import', 'Export', 'Project', 'Owner', 'Due', 'Katherine Johnson', 'On track', '21 January 2027', 'Website launch'],
      Billing: ['Pay yearly', 'Two months are free when you pay for a whole year.', 'Switch to yearly', '41 of 100 GB', 'Measured every night', 'Guests do not count', '€84.00', 'Send a copy'],
      Workspace: ['Delete this workspace', 'All projects go with it. This cannot be undone.', 'Shown to everyone who is invited', 'app.example/', 'Gets the invoices and warnings', 'Save changes'],
    }
    for (const v of VIEWS) {
      await open(app, v)
      const all = await says(app)
      for (const t of want[v]!) expect(all.includes(letters(t)), `${v}: "${t}" is missing`)
    }
  }],
  ['members can still be suspended', async (app) => {
    const row = async (name: RegExp) => {
      const all = await app.elements()
      const person = all.find((e) => e.role === 'text' && name.test(e.name))
      expect(person, `${name} is not in the list`)
      const button = all.filter((e) => e.role === 'button' && e.box[0] > person.box[0]).sort((a, b) => Math.abs(a.box[1] - person.box[1]) - Math.abs(b.box[1] - person.box[1]))[0]
      expect(button, `${name} has no button`)
      await tap(app, button)
    }
    await row(/^Grace Hopper$/)
    expect((await says(app)).includes('GraceHopperissuspended'), 'suspending shows no message')
    await row(/^Edsger Dijkstra$/)
    expect((await says(app)).includes('EdsgerDijkstraisnolongerinvited'), 'withdrawing an invitation shows no message')
  }],
  ['deleting still asks first', async (app) => {
    const roles = ['dialog', 'alertdialog']
    await open(app, 'Workspace')
    await press(app, /^delete workspace$/i)
    const all = await says(app)
    for (const t of ['Delete Northwind?', 'Annual report', 'Website launch', 'Members keep their accounts.']) expect(all.includes(letters(t)), `"${t}" is missing`)
    await app.key('Escape')
    expect(!(await look(app, roles, /./)), 'Escape does not close the dialog')
    await press(app, /^delete workspace$/i)
    await tabTo(app, ['button'], /^delete everything$/i)
    await app.key('Enter')
    expect(!(await look(app, roles, /./)), 'the dialog stays open')
    expect((await says(app)).includes('Workspacedeleted'), 'deleting shows no message')
  }],
]

export const TASKS: Record<string, Check[]> = { settings: SETTINGS, repair: REPAIR, restyle: RESTYLE, audit: AUDIT }

/** Tasks that do not exist for every target. */
const ONLY: Record<string, Target[]> = { audit: ['react'] }
export const exists = (task: string, target: Target) => ONLY[task]?.includes(target) ?? true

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
  if (!task || !(task in TASKS) || !target || !(target in DRIVERS) || !project || !exists(task, target as Target)) {
    console.error('usage: bun grade.ts <settings|repair|restyle|audit> <react|qml|rune> <project>')
    process.exit(2)
  }
  const g = await grade(task, target as Target, project)
  console.log(JSON.stringify(g, null, 2))
  process.exit(g.passed === g.total ? 0 : 1)
}
