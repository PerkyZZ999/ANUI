import type { ReactNode } from 'react'

export type CardProps = {
  /** Stable ID, also used by ANUI to find the element. */
  id: string
  title: string
  children?: ReactNode
  className?: string
}

export function Card({ id, title, children, className = '' }: CardProps) {
  return (
    <section
      id={id}
      data-anui-id={id}
      role="group"
      aria-labelledby={`${id}-title`}
      className={`flex flex-col items-start gap-anui-lg rounded-anui-lg border border-anui-border bg-anui-surface p-anui-lg text-anui-body text-anui-text ${className}`}
    >
      <h2 id={`${id}-title`} data-anui-id={`${id}-title`} className="text-anui-title">{title}</h2>
      {children}
    </section>
  )
}
