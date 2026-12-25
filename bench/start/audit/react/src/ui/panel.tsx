import type { ReactNode } from 'react'

const TONES = {
  plain: 'border border-line bg-page',
  tint: 'bg-tint',
  accent: 'bg-accent text-white',
}

export interface PanelProps {
  tone?: keyof typeof TONES
  /** No inner space, for content that goes up to the edge. */
  flush?: boolean
  children: ReactNode
}

export const Panel = ({ tone = 'plain', flush = false, children }: PanelProps) => (
  <section className={`overflow-hidden rounded-lg ${flush ? '' : 'p-4'} ${TONES[tone]}`}>{children}</section>
)
