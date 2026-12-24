// A QML project whose Main.qml has an Item as its root. The program in `qml/` holds the window.
import { type ChildProcess, execFileSync, spawn } from 'node:child_process'
import { existsSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { createInterface } from 'node:readline'
import { type App, type Driver, type Element, Image, SIZE, scratch } from './app.ts'

const SOURCE = join(import.meta.dirname, 'qml')

/** Built outside the source folder, which may be read-only. */
export function buildProgram(): string {
  const dir = process.env.GRADER_QML_BUILD ?? join(SOURCE, 'build')
  if (!process.env.GRADER_QML_BUILD || !existsSync(join(dir, 'grader-qml'))) {
    execFileSync('cmake', ['-S', SOURCE, '-B', dir, '-DCMAKE_BUILD_TYPE=Release'], { stdio: ['ignore', 'ignore', 'pipe'] })
    execFileSync('cmake', ['--build', dir], { stdio: ['ignore', 'ignore', 'pipe'] })
  }
  return join(dir, 'grader-qml')
}

export const driver: Driver = {
  async build(project) {
    const program = buildProgram()
    const main = join(project, 'Main.qml')
    if (!existsSync(main)) throw new Error('there is no Main.qml')
    return () => start(program, main)
  },
}

async function start(program: string, main: string): Promise<App> {
  const child: ChildProcess = spawn(program, [main, String(SIZE.width), String(SIZE.height)], {
    env: { ...process.env, QT_QPA_PLATFORM: 'offscreen', QT_QUICK_BACKEND: 'software', QT_QUICK_CONTROLS_STYLE: '' },
    stdio: ['pipe', 'pipe', 'pipe'],
  })
  let errors = ''
  child.stderr!.on('data', (d) => (errors += d))
  const lines = createInterface({ input: child.stdout! })[Symbol.asyncIterator]()
  const ask = async (command: object): Promise<any> => {
    child.stdin!.write(JSON.stringify(command) + '\n')
    return answer()
  }
  const answer = async () => {
    const { value, done } = await lines.next()
    if (done) throw new Error(`the application ended: ${errors.trim().slice(0, 500)}`)
    return JSON.parse(value)
  }
  await answer()
  const file = join(scratch(), 'shot.png')
  return {
    elements: async () => (await ask({ do: 'elements' })) as Element[],
    tap: (x, y) => ask({ do: 'tap', x, y }),
    key: (name) => ask({ do: 'key', name }),
    type: (text) => ask({ do: 'type', text }),
    wait: (ms) => ask({ do: 'wait', ms }),
    image: async () => {
      await ask({ do: 'image', file })
      return Image.decode(readFileSync(file))
    },
    lostText: () => ask({ do: 'lostText' }),
    close: async () => void child.kill(),
  }
}
