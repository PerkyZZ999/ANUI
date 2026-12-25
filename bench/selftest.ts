// Test the graders. A starting project must fail, exactly where it should, and a finished one must
// pass everything. Usage: bun selftest.ts [react|qml|rune]...
import { mkdirSync, rmSync } from 'node:fs'
import { join } from 'node:path'
import { type Target, scratch } from './drivers/app.ts'
import { buildProgram } from './drivers/qml.ts'
import { exists, grade } from './grade.ts'
import { prepare } from './prepare.ts'

/** Checks that the untouched project fails. Everything else in it already works. */
const SEEDED: Record<string, string[]> = {
  repair: ['all text can be read', 'the delete button has a name', 'the time of saving is legible', 'focus can be seen on every button'],
  audit: [
    'no text is cut off in a view', 'no text covers another', 'people who are suspended are legible', 'the notes on usage are legible', 'every control has a name',
    'Tab follows the order on the screen', 'focus can be seen on every button', 'all of the dialog can be reached', 'a message does not cover the button',
  ],
  restyle: ['the new accent is used', 'the old accent is gone'],
}

const targets = (process.argv.slice(2).length ? process.argv.slice(2) : ['react', 'qml', 'rune']) as Target[]
if (targets.includes('qml')) process.env.GRADER_QML_BUILD = join(buildProgram(), '..')
const root = scratch()
let failed = false

async function test(name: string, target: Target, task: string, solved: 'anui' | 'plain' | undefined, want: string[] | 'all') {
  const dir = join(root, name.replaceAll(' ', '-'))
  mkdirSync(dir)
  prepare(task, target, dir, { solved })
  const g = await grade(task, target, dir)
  const bad = g.checks.filter((c) => !c.pass)
  const ok = g.built && (want === 'all' ? g.passed === 0 : bad.map((c) => c.name).sort().join() === [...want].sort().join())
  console.log(`${ok ? 'pass' : 'FAIL'}  ${name}: ${g.passed} of ${g.total}`)
  if (!ok) for (const c of bad) console.log(`        ${c.name}: ${c.why}`)
  failed ||= !ok
}

// Two or three projects per target at a time.
await Promise.all(targets.map(async (t) => {
  const settings = async () => {
    await test(`${t} settings untouched`, t, 'settings', undefined, 'all')
    await test(`${t} settings by ANUI`, t, 'settings', 'anui', [])
    // There is no second RUNE solution yet; see README.md.
    if (t !== 'rune') await test(`${t} settings without ANUI`, t, 'settings', 'plain', [])
  }
  const others = async () => {
    for (const task of ['repair', 'restyle']) {
      await test(`${t} ${task} untouched`, t, task, undefined, SEEDED[task]!)
      await test(`${t} ${task} solved`, t, task, 'plain', [])
    }
  }
  const audit = async () => {
    await test(`${t} audit untouched`, t, 'audit', undefined, SEEDED.audit!)
    await test(`${t} audit solved`, t, 'audit', 'plain', [])
    await test(`${t} audit solved in another way`, t, 'audit', 'anui', [])
  }
  await Promise.all([settings(), others(), exists('audit', t) && audit()])
}))
rmSync(root, { recursive: true })
process.exit(failed ? 1 : 0)
