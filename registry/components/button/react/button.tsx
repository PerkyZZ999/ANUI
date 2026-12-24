import type { ComponentProps } from 'react'

const variants = {
  primary: 'bg-anui-accent text-anui-on-accent hover:bg-anui-accent-hover',
  secondary: 'border border-anui-control-border bg-anui-control text-anui-text hover:bg-anui-control-hover',
  ghost: 'bg-transparent text-anui-text hover:bg-anui-control-hover',
  danger: 'bg-anui-danger text-anui-on-accent',
}

export type ButtonProps = ComponentProps<'button'> & {
  /** Stable ID, also used by ANUI to find the element. */
  id: string
  variant?: keyof typeof variants
}

export function Button({ id, variant = 'secondary', className = '', ...props }: ButtonProps) {
  return (
    <button
      type="button"
      id={id}
      data-anui-id={id}
      className={`inline-flex h-anui-control shrink-0 items-center justify-center rounded-anui-md px-anui-lg text-anui-label whitespace-nowrap outline-offset-(--anui-focus-offset) outline-anui-focus focus-visible:outline-(length:--anui-focus-width) disabled:pointer-events-none disabled:opacity-50 ${variants[variant]} ${className}`}
      {...props}
    />
  )
}
