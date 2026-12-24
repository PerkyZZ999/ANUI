import { Select as Base } from '@base-ui/react/select'
import { Icon } from './icon.tsx'

export type SelectOption = { value: string; label: string }
export type SelectProps = {
  /** Stable ID of the trigger. Options get `<id>-option-<value>`. */
  id: string
  /** Accessible name. Show the same text in a Label. */
  label: string
  options: SelectOption[]
  value: string
  onValueChange?: (value: string) => void
  disabled?: boolean
  name?: string
}

export function Select({ id, label, options, value, onValueChange, ...props }: SelectProps) {
  return (
    <Base.Root items={options} value={value} onValueChange={(v) => v !== null && onValueChange?.(v)} {...props}>
      <Base.Trigger
        id={id}
        data-anui-id={id}
        aria-label={label}
        className="flex h-anui-control w-full items-center justify-between gap-anui-sm rounded-anui-md border border-anui-control-border bg-anui-control px-anui-md text-anui-body text-anui-text outline-offset-(--anui-focus-offset) outline-anui-focus focus-visible:outline-(length:--anui-focus-width) hover:bg-anui-control-hover data-disabled:pointer-events-none data-disabled:opacity-50"
      >
        <Base.Value />
        <Base.Icon>
          <Icon name="chevron-down" />
        </Base.Icon>
      </Base.Trigger>
      <Base.Portal>
        <Base.Positioner sideOffset={4} alignItemWithTrigger={false} className="z-50">
          <Base.Popup
            data-anui-id={`${id}-listbox`}
            className="max-h-(--available-height) min-w-(--anchor-width) overflow-y-auto overscroll-contain rounded-anui-md border border-anui-control-border bg-anui-surface-raised p-anui-xs text-anui-body text-anui-text shadow-anui-overlay outline-none"
          >
            {options.map((o) => (
              <Base.Item
                key={o.value}
                value={o.value}
                data-anui-id={`${id}-option-${o.value}`}
                className="flex h-anui-control items-center justify-between gap-anui-sm rounded-anui-sm px-anui-sm outline-none data-highlighted:bg-anui-selected"
              >
                <Base.ItemText>{o.label}</Base.ItemText>
                <Base.ItemIndicator>
                  <Icon name="check" />
                </Base.ItemIndicator>
              </Base.Item>
            ))}
          </Base.Popup>
        </Base.Positioner>
      </Base.Portal>
    </Base.Root>
  )
}
