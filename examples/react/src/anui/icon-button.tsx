import type { ComponentProps } from 'react'
import { Icon, type IconName } from './icon.tsx'

const variants = {
  secondary: 'border border-anui-control-border bg-anui-control hover:bg-anui-control-hover',
  ghost: 'bg-transparent hover:bg-anui-control-hover',
}

export type IconButtonProps = Omit<ComponentProps<'button'>, 'children'> & {
  /** Stable ID, also used by ANUI to find the element. */
  id: string
  /** Accessible name. Required, because the icon says nothing to a screen reader. */
  label: string
  icon: IconName
  variant?: keyof typeof variants
}

export function IconButton({ id, label, icon, variant = 'ghost', className = '', ...props }: IconButtonProps) {
  return (
    <button
      type="button"
      id={id}
      data-anui-id={id}
      aria-label={label}
      title={label}
      className={`inline-flex size-anui-control shrink-0 items-center justify-center rounded-anui-md text-anui-text outline-offset-(--anui-focus-offset) outline-anui-focus focus-visible:outline-(length:--anui-focus-width) disabled:pointer-events-none disabled:opacity-50 ${variants[variant]} ${className}`}
      {...props}
    >
      <Icon name={icon} />
    </button>
  )
}
