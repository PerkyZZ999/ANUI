import { Switch as Base } from '@base-ui/react/switch'

export type SwitchProps = {
  /** Stable ID, also used by ANUI to find the element. */
  id: string
  /** Accessible name. Show the same text in a Label. */
  label: string
  checked: boolean
  onCheckedChange?: (checked: boolean) => void
  disabled?: boolean
  name?: string
}

export function Switch({ id, label, onCheckedChange, ...props }: SwitchProps) {
  return (
    <Base.Root
      id={id}
      data-anui-id={id}
      aria-label={label}
      onCheckedChange={(checked) => onCheckedChange?.(checked)}
      className="inline-flex h-5 w-9 shrink-0 items-center rounded-full border border-anui-control-border bg-anui-control p-0.5 outline-offset-(--anui-focus-offset) outline-anui-focus focus-visible:outline-(length:--anui-focus-width) transition-colors duration-(--anui-motion-fast) data-checked:border-anui-accent data-checked:bg-anui-accent data-disabled:opacity-50"
      {...props}
    >
      <Base.Thumb className="size-3.5 rounded-full bg-anui-control-border transition-transform duration-(--anui-motion-fast) data-checked:translate-x-4 data-checked:bg-anui-on-accent" />
    </Base.Root>
  )
}
