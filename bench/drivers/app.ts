// What a grader needs from an application, whatever it is built with. Nothing here uses ANUI: things
// are found by role and visible name, input goes to coordinates, and colors come from pixels.
import { mkdtempSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { inflateSync } from 'node:zlib'

export type Target = 'react' | 'qml' | 'rune'

export interface Element {
  /** ARIA name of the role. */
  role: string
  name: string
  value: string
  checked: boolean
  focused: boolean
  focusable: boolean
  /** Left, top, width, height in window pixels. */
  box: [number, number, number, number]
}

export interface App {
  elements(): Promise<Element[]>
  tap(x: number, y: number): Promise<void>
  key(name: string): Promise<void>
  type(text: string): Promise<void>
  wait(ms: number): Promise<void>
  image(): Promise<Image>
  /** Texts that cannot be read in full: cut off, or outside the window. With `down`, also above and below; React only. */
  lostText(down?: boolean): Promise<string[]>
  close(): Promise<void>
}

export interface Driver {
  /** Build once. Returns how to start a fresh instance. */
  build(project: string): Promise<() => Promise<App>>
}

export const SIZE = { width: 800, height: 560 }
export const scratch = () => mkdtempSync(join(tmpdir(), 'grade-'))

/** 8-bit RGB pixels. */
export class Image {
  constructor(readonly width: number, readonly height: number, readonly data: Uint8Array) {}

  /** Just enough PNG for screenshots: 8 bits per channel, not interlaced. */
  static decode(png: Buffer): Image {
    let at = 8
    let [width, height, channels] = [0, 0, 0]
    const parts: Buffer[] = []
    while (at < png.length) {
      const length = png.readUInt32BE(at)
      const kind = png.toString('latin1', at + 4, at + 8)
      const body = png.subarray(at + 8, at + 8 + length)
      if (kind === 'IHDR') {
        width = body.readUInt32BE(0)
        height = body.readUInt32BE(4)
        channels = { 2: 3, 6: 4 }[body[9]!] ?? 0
        if (body[8] !== 8 || !channels || body[12]) throw new Error('unexpected kind of PNG')
      }
      if (kind === 'IDAT') parts.push(body)
      at += length + 12
    }
    const raw = inflateSync(Buffer.concat(parts))
    const stride = width * channels
    const out = new Uint8Array(width * height * 3)
    let previous = new Uint8Array(stride)
    for (let y = 0; y < height; y++) {
      const filter = raw[y * (stride + 1)]
      const row = new Uint8Array(raw.subarray(y * (stride + 1) + 1, (y + 1) * (stride + 1)))
      for (let i = 0; i < stride; i++) {
        const a = i >= channels ? row[i - channels]! : 0
        const b = previous[i]!
        const c = i >= channels ? previous[i - channels]! : 0
        const p = a + b - c
        const [pa, pb, pc] = [Math.abs(p - a), Math.abs(p - b), Math.abs(p - c)]
        const paeth = pa <= pb && pa <= pc ? a : pb <= pc ? b : c
        row[i]! += [0, a, b, (a + b) >> 1, paeth][filter!]!
      }
      for (let x = 0; x < width; x++) out.set(row.subarray(x * channels, x * channels + 3), (y * width + x) * 3)
      previous = row
    }
    return new Image(width, height, out)
  }

  *pixels(box: Element['box'] = [0, 0, this.width, this.height]): Generator<[number, number, number]> {
    const [x0, y0] = [Math.max(0, Math.floor(box[0])), Math.max(0, Math.floor(box[1]))]
    const [x1, y1] = [Math.min(this.width, Math.ceil(box[0] + box[2])), Math.min(this.height, Math.ceil(box[1] + box[3]))]
    for (let y = y0; y < y1; y++) {
      for (let x = x0; x < x1; x++) {
        const i = (y * this.width + x) * 3
        yield [this.data[i]!, this.data[i + 1]!, this.data[i + 2]!]
      }
    }
  }

  /** Mean relative luminance, 0 black to 1 white. */
  brightness(): number {
    let [sum, n] = [0, 0]
    for (const p of this.pixels()) {
      sum += luminance(p)
      n++
    }
    return sum / n
  }

  /** Pixels close to a color. */
  count(color: [number, number, number], within = 6): number {
    let n = 0
    for (const p of this.pixels()) if (p.every((v, i) => Math.abs(v - color[i]!) <= within)) n++
    return n
  }

  /** WCAG contrast between the commonest color of an area and the one that stands out most. */
  contrast(box: Element['box']): number {
    const seen = new Map<string, { p: [number, number, number]; n: number }>()
    for (const p of this.pixels(box)) {
      const e = seen.get(p.join()) ?? { p, n: 0 }
      e.n++
      seen.set(p.join(), e)
    }
    const all = [...seen.values()].sort((a, b) => b.n - a.n)
    if (!all.length) return 1
    const back = luminance(all[0]!.p)
    return Math.max(...all.filter((e) => e.n >= 3).map((e) => ratio(luminance(e.p), back)))
  }

  differing(other: Image, box: Element['box']): number {
    const theirs = other.pixels(box)
    let n = 0
    for (const p of this.pixels(box)) {
      const q = theirs.next().value as [number, number, number]
      if (p.some((v, i) => Math.abs(v - q[i]!) > 8)) n++
    }
    return n
  }
}

function luminance([r, g, b]: [number, number, number]): number {
  const f = (v: number) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4)
  return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b)
}

const ratio = (a: number, b: number) => (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05)
