export type SeparatorProps = {
  /** Stable ID, also used by ANUI to find the element. */
  id: string
  orientation?: 'horizontal' | 'vertical'
}

export function Separator({ id, orientation = 'horizontal' }: SeparatorProps) {
  return (
    <div
      id={id}
      data-anui-id={id}
      role="separator"
      aria-orientation={orientation}
      className={`shrink-0 self-stretch bg-anui-border ${orientation === 'horizontal' ? 'h-px' : 'w-px'}`}
    />
  )
}
