import { type ComponentProps, useId } from 'react'
import { Hint } from './hint.tsx'

export interface FieldProps extends ComponentProps<'input'> {
  label: string
  hint: string
  /** Fixed text in front of what is typed. */
  prefix?: string
}

export function Field({ label, hint, prefix, ...props }: FieldProps) {
  const id = useId()
  return (
    <div className="space-y-1">
      <label htmlFor={id} className="font-medium">
        {label}
      </label>
      <div className="flex h-9 w-80 items-center rounded border border-edge px-3 focus-within:outline-2 focus-within:outline-accent">
        {prefix && <span className="text-muted">{prefix}</span>}
        <input id={id} aria-describedby={`${id}-hint`} className="min-w-0 flex-1 outline-none" {...props} />
      </div>
      <Hint id={`${id}-hint`}>{hint}</Hint>
    </div>
  )
}
