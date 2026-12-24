import type { ComponentProps } from 'react'

export type LabelProps = ComponentProps<'label'> & {
  /** Stable ID, also used by ANUI to find the element. */
  id: string
  /** ID of the control this text names. Clicking the label activates it. */
  htmlFor: string
}

export function Label({ id, className = '', ...props }: LabelProps) {
  return <label id={id} data-anui-id={id} className={`text-anui-label text-anui-text ${className}`} {...props} />
}
