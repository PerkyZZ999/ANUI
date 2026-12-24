import { Checkbox as Base } from '@base-ui/react/checkbox'
import { Icon } from './icon.tsx'

export type CheckboxProps = {
  /** Stable ID, also used by ANUI to find the element. */
  id: string
  /** Visible text next to the box, and the accessible name. */
  label: string
  checked: boolean
  onCheckedChange?: (checked: boolean) => void
  disabled?: boolean
  name?: string
}

export function Checkbox({ id, label, onCheckedChange, disabled = false, ...props }: CheckboxProps) {
  return (
    <label className={`inline-flex min-h-anui-control items-center gap-anui-sm text-anui-body text-anui-text ${disabled ? 'opacity-50' : ''}`}>
      <Base.Root
        id={id}
        data-anui-id={id}
        aria-label={label}
        disabled={disabled}
        onCheckedChange={(checked) => onCheckedChange?.(checked)}
        className="flex size-anui-indicator shrink-0 items-center justify-center rounded-anui-sm border border-anui-control-border bg-anui-control text-anui-on-accent outline-offset-(--anui-focus-offset) outline-anui-focus focus-visible:outline-(length:--anui-focus-width) data-checked:border-anui-accent data-checked:bg-anui-accent"
        {...props}
      >
        <Base.Indicator>
          <Icon name="check" className="size-3!" />
        </Base.Indicator>
      </Base.Root>
      {label}
    </label>
  )
}
