// Run an agent on the tasks and grade the results.
//
//   bun trial.ts --tasks repair --targets react --arms A,B --trials 1
//
// The default agent is a fake one that costs nothing and has no network. It tests the runner and
// the graders. `--agent claude` SPENDS MONEY: a person must have approved the cost. See README.md.
import { execFileSync, spawn } from 'node:child_process'
import { cpSync, createWriteStream, existsSync, mkdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs'
import { homedir, tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { parseArgs } from 'node:util'
import type { Target } from './drivers/app.ts'
import { buildProgram } from './drivers/qml.ts'
import { exists, TASKS } from './grade.ts'
import { prepare } from './prepare.ts'

const HERE = import.meta.dirname
const REPO = resolve(HERE, '..')
const HOME = homedir()

const { values: o } = parseArgs({
  options: {
    tasks: { type: 'string', default: Object.keys(TASKS).join() },
    targets: { type: 'string', default: 'react,qml,rune' },
    arms: { type: 'string', default: 'A,B,C' },
    trials: { type: 'string', default: '1' },
    minutes: { type: 'string', default: '30' },
    seed: { type: 'string', default: '1' },
    agent: { type: 'string', default: 'fake' },
    model: { type: 'string', default: 'claude-opus-5-6' },
    /** Most a single run may cost, in US dollars. Needed for a real agent. */
    budget: { type: 'string' },
    out: { type: 'string', default: join(HERE, 'results') },
  },
})

/** A: no ANUI. B: ANUI on the command line. C: ANUI over MCP. */
type Arm = 'A' | 'B' | 'C'
interface Run { task: string; target: Target; arm: Arm; trial: number }

const stop = (message: string): never => {
  console.error(message)
  process.exit(2)
}

/** Does nothing in arm A, and copies a finished solution in the others. Always claims success. */
const fake = (arm: Arm) => ['sh', '-c', `cat >/dev/null; ${arm === 'A' ? '' : 'cp -rT /solution /work; '}echo "RESULT: done"`]

/** Passed on by name. The first one that is set is used, and it is removed from everything kept. */
const CREDENTIALS = ['CLAUDE_CODE_OAUTH_TOKEN', 'ANTHROPIC_API_KEY']
const credential = CREDENTIALS.find((k) => process.env[k])
const redact = (text: string) => (credential ? text.replaceAll(process.env[credential]!, '[removed]') : text)

/** The same for every arm, except the MCP server. No settings, plugins or servers of the person who runs this. */
const claude = (arm: Arm) => [
  '/tools/claude', '--print', '--verbose', '--output-format', 'stream-json', '--no-session-persistence',
  '--model', o.model, '--max-budget-usd', o.budget!, '--permission-mode', 'bypassPermissions', '--setting-sources', '',
  '--strict-mcp-config', '--mcp-config', JSON.stringify({ mcpServers: arm === 'C' ? { anui: { command: 'anui', args: ['mcp'] } } : {} }),
]

/** What the agent reports about itself. Nothing is estimated: what is missing stays null. */
function report(log: string) {
  const events = log.split('\n').flatMap((line) => {
    try {
      return [JSON.parse(line)]
    } catch {
      return []
    }
  })
  const start = events.find((e) => e.type === 'system' && e.subtype === 'init')
  const end = events.findLast((e) => e.type === 'result')
  const calls: Record<string, number> = {}
  for (const e of events) if (e.type === 'assistant') for (const c of e.message?.content ?? []) if (c.type === 'tool_use') calls[c.name] = (calls[c.name] ?? 0) + 1
  return {
    text: String(end?.result ?? ''),
    facts: {
      model: start?.model ?? null, version: start?.claude_code_version ?? null, servers: start?.mcp_servers ?? null,
      ending: end?.subtype ?? null, failed: end?.is_error ?? null, costUsd: end?.total_cost_usd ?? null, turns: end?.num_turns ?? null, usage: end?.usage ?? null, calls,
    },
  }
}

const HINT: Record<Arm, string> = {
  A: '',
  B: '\nThe command `anui` is available. Instructions for it are in /anui/skills.\n',
  C: '\nThe MCP server `anui` is available. Instructions for it are in /anui/skills.\n',
}

/** The same order for the same seed. Mixing the arms spreads changes of a service over all of them. */
function shuffle<T>(list: T[], seed: number): T[] {
  let s = seed >>> 0
  const random = () => {
    s = (s + 0x6d2b79f5) >>> 0
    let t = Math.imul(s ^ (s >>> 15), 1 | s)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 2 ** 32
  }
  const out = [...list]
  for (let i = out.length - 1; i > 0; i--) {
    const j = Math.floor(random() * (i + 1))
    ;[out[i], out[j]] = [out[j]!, out[i]!]
  }
  return out
}

/** The parts of ANUI that a person who installed it would have. No scenarios, examples or benchmark. */
function installAnui(to: string) {
  for (const part of ['registry', 'skills', 'assets', 'adapters', 'llms.txt']) cpSync(join(REPO, part), join(to, part), { recursive: true })
  mkdirSync(join(to, 'bin'))
  cpSync(join(REPO, 'target/release/anui'), join(to, 'bin/anui'))
  // CMake remembers where it ran, so the driver is built again in its new place.
  rmSync(join(to, 'adapters/qml/build'), { recursive: true, force: true })
}

/**
 * A machine that is new for every call: the system and toolchains can be read, the home folder is
 * empty, there is no network unless `online`, and nothing but /work survives.
 */
function sandbox(work: string, binds: [string, string][] = [], online = false): string[] {
  const args = ['--die-with-parent', '--unshare-all', '--new-session', '--proc', '/proc', '--dev', '/dev', '--tmpfs', '/tmp', '--dir', '/home/agent']
  for (const p of ['/usr', '/etc/ssl', '/etc/fonts', '/etc/ld.so.cache', '/etc/ld.so.conf', '/etc/ld.so.conf.d', '/etc/alternatives']) if (existsSync(p)) args.push('--ro-bind', p, p)
  for (const [link, to] of [['/bin', 'usr/bin'], ['/lib', 'usr/lib'], ['/lib64', 'usr/lib64'], ['/sbin', 'usr/bin']]) args.push('--symlink', to!, link!)
  // Toolchains and download caches, with changes thrown away. Not the folders around them, which may hold credentials.
  for (const dir of ['.cargo/registry', '.cargo/git', '.rustup', '.bun/install/cache', '.cache/ms-playwright']) {
    if (existsSync(join(HOME, dir))) args.push('--overlay-src', join(HOME, dir), '--tmp-overlay', `/home/agent/${dir}`)
  }
  const node = realpathSync(execFileSync('node', ['-p', 'process.execPath']).toString().trim())
  args.push('--ro-bind', process.execPath, '/tools/bun', '--symlink', 'bun', '/tools/bunx', '--ro-bind', node, '/tools/node')
  if (online) {
    args.push('--share-net')
    for (const p of ['/etc/resolv.conf', '/etc/hosts', '/etc/nsswitch.conf', '/etc/ca-certificates']) if (existsSync(p)) args.push('--ro-bind', p, p)
  }
  args.push('--bind', work, '/work', '--chdir', '/work')
  for (const [from, to] of binds) args.push('--ro-bind', from, to)
  return args
}

/** All the environment there is inside. Not given as arguments, because any program can read those. */
const ENV = { HOME: '/home/agent', PATH: '/anui/bin:/tools:/usr/bin', LANG: 'C.UTF-8', PLAYWRIGHT_SKIP_BROWSER_GC: '1' }

interface Ended { code: number | null; timedOut: boolean; seconds: number }

function run(args: string[], input: string, log: string, minutes: number, env: Record<string, string> = {}): Promise<Ended> {
  return new Promise((done, fail) => {
    const began = Date.now()
    const child = spawn('/usr/bin/bwrap', args, { stdio: ['pipe', 'pipe', 'pipe'], env: { ...ENV, ...env } })
    const file = createWriteStream(log)
    child.stdout.pipe(file, { end: false })
    let errors = ''
    child.stderr.on('data', (d) => (errors += d))
    let timedOut = false
    // Everything inside dies with the first process, because it has its own process namespace.
    const timer = setTimeout(() => {
      timedOut = true
      child.kill('SIGKILL')
    }, minutes * 60_000)
    child.on('error', fail)
    child.on('close', (code) => {
      clearTimeout(timer)
      if (errors) writeFileSync(`${log}.errors`, redact(errors))
      file.end(() => done({ code, timedOut, seconds: Math.round((Date.now() - began) / 1000) }))
    })
    child.stdin.on('error', () => {})
    child.stdin.end(input)
  })
}

const git = (cwd: string, ...args: string[]) =>
  execFileSync('git', ['-c', 'user.name=bench', '-c', 'user.email=bench@example.invalid', '-c', 'commit.gpgsign=false', ...args], { cwd, maxBuffer: 1 << 28 }).toString()

async function trial(r: Run, anui: string, program: string) {
  const name = `${r.task}-${r.target}-${r.arm}-${r.trial}`
  const out = join(resolve(o.out), name)
  if (existsSync(out)) stop(`${out} exists; results are never overwritten`)
  const box = join(tmpdir(), `bench-${process.pid}-${name}`)
  const [work, solution, home] = ['work', 'solution', 'anui'].map((d) => join(box, d)) as [string, string, string]
  for (const d of [out, work, solution]) mkdirSync(d, { recursive: true })
  prepare(r.task, r.target, work, { anui: r.arm !== 'A' })
  git(work, 'init', '-q')
  git(work, 'add', '-A')
  git(work, 'commit', '-qm', 'Start')

  const brief = [r.task, 'common', r.target].map((n) => readFileSync(join(HERE, 'tasks', `${n}.md`), 'utf8')).join('') + HINT[r.arm]
  writeFileSync(join(out, 'prompt.md'), brief)
  const real = o.agent === 'claude'
  const args = sandbox(work, real ? [[realpathSync(join(HOME, '.local/bin/claude')), '/tools/claude']] : [], real)
  if (r.arm !== 'A') {
    if (!real) {
      prepare(r.task, r.target, solution, { anui: true, solved: 'anui' })
      args.push('--ro-bind', solution, '/solution')
    }
    // Adapters build their drivers beside themselves, so each trial gets its own copy to write to.
    cpSync(anui, home, { recursive: true })
    args.push('--bind', home, '/anui')
  }
  const log = join(out, 'transcript.txt')
  const secret: Record<string, string> = real ? { [credential!]: process.env[credential!]!, DISABLE_AUTOUPDATER: '1', CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC: '1' } : {}
  const ended = await run([...args, ...(real ? claude(r.arm) : fake(r.arm))], brief, log, Number(o.minutes), secret)
  const transcript = redact(readFileSync(log, 'utf8'))
  writeFileSync(log, transcript)
  const told = real ? report(transcript) : { text: transcript, facts: { calls: undefined } }
  git(work, 'add', '-A')
  // A refused login or a service that is down says nothing about the arm. Stop, rather than spend on more.
  if (real && !Object.keys(told.facts.calls ?? {}).length) throw new Error(`the agent did nothing: ${told.text || 'no report'}; see ${log}`)
  writeFileSync(join(out, 'changes.patch'), redact(git(work, 'diff', '--cached', '--binary', 'HEAD')))

  // A new machine again: the project is somebody else's code by now. The agent never saw this folder.
  const graded = join(out, 'grade.json')
  const binds: [string, string][] = [[HERE, '/bench'], [resolve(program, '..'), '/grader-qml']]
  await run([...sandbox(work, binds), 'bun', '/bench/grade.ts', r.task, r.target, '/work'], '', graded, 15, { GRADER_QML_BUILD: '/grader-qml' })
  let grade: { passed: number; total: number } | null = null
  try {
    grade = JSON.parse(readFileSync(graded, 'utf8'))
  } catch {
    // Trouble with the grader is not a result of the agent.
  }
  const claim = [...told.text.matchAll(/RESULT: (done|incomplete)/g)].at(-1)?.[1] ?? 'none'
  const success = grade ? grade.passed === grade.total : 'not graded'
  const result = {
    ...r, agent: o.agent, ...told.facts, date: new Date().toISOString(), anui: git(REPO, 'rev-parse', 'HEAD').trim(), ...ended,
    success, passed: grade?.passed ?? null, total: grade?.total ?? null, claim, falseClaim: claim === 'done' && success === false,
  }
  writeFileSync(join(out, 'result.json'), JSON.stringify(result, null, 2) + '\n')
  rmSync(box, { recursive: true, force: true })
  console.log(`${name}: ${grade ? `${grade.passed} of ${grade.total}` : 'NOT GRADED'}, says ${claim}, ${ended.seconds} s${ended.timedOut ? ', out of time' : ''}`)
  return result
}

const pick = <T extends string>(text: string, known: readonly T[]) => text.split(',').map((x) => (known.includes(x as T) ? (x as T) : stop(`unknown: ${x}`)))
const [tasks, targets, arms] = [pick(o.tasks, Object.keys(TASKS)), pick(o.targets, ['react', 'qml', 'rune'] as const), pick(o.arms, ['A', 'B', 'C'] as const)]
for (const task of tasks) for (const target of targets) if (!exists(task, target)) console.log(`${task} does not exist for ${target}: not run`)
const runs = shuffle(
  tasks.flatMap((task) => targets.filter((target) => exists(task, target)).flatMap((target) => arms.flatMap((arm) => Array.from({ length: Number(o.trials) }, (_, i) => ({ task, target, arm, trial: i + 1 }))))),
  Number(o.seed),
)
if (!runs.length) stop('nothing to run')
if (o.agent === 'claude') {
  if (!(Number(o.budget) > 0)) stop('--agent claude spends money: give the approved limit per run with --budget')
  if (!credential) stop(`--agent claude needs one of ${CREDENTIALS.join(', ')}`)
  console.log(`${runs.length} paid runs with ${o.model}, at most about ${(runs.length * Number(o.budget)).toFixed(2)} US dollars in all`)
} else if (o.agent !== 'fake') stop(`unknown agent: ${o.agent}`)
for (const f of ['target/release/anui', 'adapters/react/node_modules']) if (!existsSync(join(REPO, f))) stop(`${f} is missing; see README.md`)

const program = buildProgram()
const anui = join(tmpdir(), `bench-anui-${process.pid}`)
mkdirSync(anui)
installAnui(anui)
const results = []
try {
  // One at a time, so that runs do not slow each other down.
  for (const r of runs) results.push(await trial(r, anui, program))
} finally {
  rmSync(anui, { recursive: true, force: true })
}
const cells = new Map<string, boolean[]>()
for (const r of results) cells.set(`${r.task} ${r.target} ${r.arm}`, [...(cells.get(`${r.task} ${r.target} ${r.arm}`) ?? []), r.success === true])
console.log('\nSuccesses per cell. Fewer than 5 trials are an anecdote, not a result.')
for (const [k, list] of [...cells].sort()) console.log(`${k}: ${list.filter(Boolean).length} of ${list.length}`)
