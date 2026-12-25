// Make the folder a trial starts with, or a finished reference for testing the graders.
import { execFileSync } from 'node:child_process'
import { cpSync, existsSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import type { Target } from './drivers/app.ts'
import { audit } from './reference/audit.ts'
import { repair } from './reference/repair.ts'

const HERE = import.meta.dirname
const ANUI = process.env.ANUI_BIN ?? resolve(HERE, '../target/debug/anui')

function replace(file: string, edits: [string, string][]) {
  let text = readFileSync(file, 'utf8')
  for (const [from, to] of edits) {
    if (text.split(from).length !== 2) throw new Error(`${file} must contain this once: ${from}`)
    text = text.replace(from, () => to)
  }
  writeFileSync(file, text)
}

/** The team's own change to the installed button. */
const ARROW: Record<Target, { file: string; edits: [string, string][] }> = {
  react: {
    file: 'src/anui/button.tsx',
    edits: [
      ["className = '', ...props }", "className = '', children, ...props }"],
      ['      {...props}\n    />', "      {...props}\n    >\n      {children}\n      {variant === 'primary' && ' →'}\n    </button>"],
    ],
  },
  qml: { file: 'anui/Button.qml', edits: [['        text: control.text\n', '        text: control.variant === "primary" ? control.text + " →" : control.text\n']] },
  rune: {
    file: 'src/anui/button.rs',
    edits: [['text(self.label.clone())', 'text(if self.variant == Variant::Primary { format!("{} →", self.label) } else { self.label.clone() })']],
  },
}

const THEME: Record<Target, string> = { react: 'src/anui/theme.css', qml: 'anui/Theme.qml', rune: 'src/anui/theme.rs' }

export function prepare(task: string, target: Target, project: string, options: { anui?: boolean; solved?: 'anui' | 'plain' } = {}) {
  const anui = (...args: string[]) => execFileSync(ANUI, [...args, '--workspace', project], { stdio: ['ignore', 'ignore', 'pipe'] })
  const overlay = (dir: string) => existsSync(dir) && cpSync(dir, project, { recursive: true })
  overlay(join(HERE, 'start/base', target))
  if (task === 'restyle') {
    anui('init', '--target', target)
    anui('add', 'button', 'card', 'checkbox', '--allow-deps', '--apply')
    replace(join(project, ARROW[target].file), ARROW[target].edits)
  }
  overlay(join(HERE, 'start', task, target))

  if (options.solved && task === 'repair') replace(join(project, repair[target].file), repair[target].edits)
  if (options.solved && task === 'audit') for (const { file, edits } of audit[options.solved]) replace(join(project, file), edits)
  if (options.solved && task === 'restyle') {
    const file = join(project, THEME[target])
    writeFileSync(file, readFileSync(file, 'utf8').replaceAll('4169e1', '0f766e'))
  }
  if (options.solved === 'plain' && task === 'settings') overlay(join(HERE, 'reference/settings', target))
  if (options.solved === 'anui' && task === 'settings') {
    anui('init', '--target', target)
    anui('compose', 'settings', '--allow-deps', '--apply')
    if (target === 'react') {
      writeFileSync(join(project, 'src/index.css'), "@import 'tailwindcss';\n@import './anui/theme.css';\n")
      writeFileSync(join(project, 'src/main.tsx'), "import { createRoot } from 'react-dom/client'\nimport './index.css'\nimport { Settings } from './settings.tsx'\n\ncreateRoot(document.getElementById('root')!).render(<Settings />)\n")
    }
    if (target === 'qml') writeFileSync(join(project, 'Main.qml'), 'import QtQuick\n\nItem {\n    Settings {\n        anchors.fill: parent\n    }\n}\n')
    if (target === 'rune') writeFileSync(join(project, 'src/main.rs'), 'mod anui;\nmod settings;\n\nfn main() {\n    settings::run();\n}\n')
  }

  // Without ANUI, the library is ordinary source.
  if (!options.anui) for (const f of ['.anui', 'anui.lock', 'anui.json']) rmSync(join(project, f), { recursive: true, force: true })
  if (target === 'react') execFileSync('bun', ['install', '--ignore-scripts'], { cwd: project, stdio: ['ignore', 'ignore', 'pipe'] })
  if (target === 'rune') {
    // The examples' lockfile pins every version this work was tested with.
    cpSync(resolve(HERE, '../examples/rune/Cargo.lock'), join(project, 'Cargo.lock'))
    execFileSync('cargo', ['update', '--offline', '--workspace'], { cwd: project, stdio: ['ignore', 'ignore', 'pipe'] })
  }
}
