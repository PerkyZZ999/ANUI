import { Tabs } from '@base-ui/react/tabs'
import { Icon, type IconName } from './icon.tsx'

export type SidebarItem = { value: string; label: string; icon: IconName }
export type SidebarProps = {
  /** Stable ID. Items get `<id>-item-<value>`. */
  id: string
  /** Accessible name, such as "Settings sections". */
  label: string
  items: SidebarItem[]
  value: string
  onValueChange?: (value: string) => void
}

export function Sidebar({ id, label, items, value, onValueChange }: SidebarProps) {
  return (
    <Tabs.Root orientation="vertical" value={value} onValueChange={(v) => onValueChange?.(String(v))} className="shrink-0">
      <Tabs.List
        id={id}
        data-anui-id={id}
        aria-label={label}
        activateOnFocus
        className="flex h-full w-48 flex-col gap-anui-xs border-r border-anui-border bg-anui-surface p-anui-sm"
      >
        {items.map((item) => (
          <Tabs.Tab
            key={item.value}
            value={item.value}
            data-anui-id={`${id}-item-${item.value}`}
            className="flex h-anui-control items-center gap-anui-sm rounded-anui-md px-anui-sm text-left text-anui-label text-anui-text-muted -outline-offset-2 outline-anui-focus focus-visible:outline-(length:--anui-focus-width) hover:bg-anui-control-hover data-active:bg-anui-selected data-active:text-anui-text"
          >
            <Icon name={item.icon} />
            {item.label}
          </Tabs.Tab>
        ))}
      </Tabs.List>
    </Tabs.Root>
  )
}
