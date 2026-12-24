import type { ComponentProps } from 'react'

export type TextInputProps = ComponentProps<'input'> & {
  /** Stable ID, also used by ANUI to find the element. */
  id: string
  /** Accessible name. Show the same text in a Label. */
  label: string
  /** Shown below the field, announced, and marks the field as invalid. */
  error?: string
}

export function TextInput({ id, label, error, className = '', ...props }: TextInputProps) {
  return (
    <div className={`flex w-full flex-col gap-anui-xs ${className}`}>
      <input
        id={id}
        data-anui-id={id}
        aria-label={label}
        aria-invalid={error ? true : undefined}
        aria-describedby={error ? `${id}-error` : undefined}
        className="h-anui-control w-full rounded-anui-md border border-anui-control-border bg-anui-control px-anui-md text-anui-body text-anui-text outline-offset-(--anui-focus-offset) outline-anui-focus focus-visible:outline-(length:--anui-focus-width) placeholder:text-anui-text-muted disabled:opacity-50 aria-invalid:border-anui-danger-text"
        {...props}
      />
      {error && (
        <p id={`${id}-error`} data-anui-id={`${id}-error`} role="alert" className="text-anui-caption text-anui-danger-text">
          {error}
        </p>
      )}
    </div>
  )
}
