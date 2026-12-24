import { Dialog as Base } from '@base-ui/react/dialog'
import type { ReactNode } from 'react'
import { IconButton } from './icon-button.tsx'

export type DialogProps = {
  /** Stable ID, also used by ANUI to find the element. */
  id: string
  open: boolean
  onOpenChange: (open: boolean) => void
  title: string
  description?: string
  children?: ReactNode
  /** Buttons at the end. Put the safe choice first: it gets the focus when nothing precedes it. */
  actions?: ReactNode
}

export function Dialog({ id, open, onOpenChange, title, description, children, actions }: DialogProps) {
  return (
    <Base.Root open={open} onOpenChange={(next) => onOpenChange(next)}>
      <Base.Portal>
        <Base.Backdrop className="fixed inset-0 z-40 bg-anui-scrim" />
        <Base.Popup
          id={id}
          data-anui-id={id}
          aria-modal="true"
          className="fixed top-1/2 left-1/2 z-50 flex w-[min(420px,calc(100vw-32px))] -translate-x-1/2 -translate-y-1/2 flex-col gap-anui-lg rounded-anui-lg border border-anui-border bg-anui-surface-raised p-anui-xl font-anui-sans text-anui-body text-anui-text shadow-anui-overlay outline-none"
        >
          <div className="flex flex-col gap-anui-sm pr-anui-control">
            <Base.Title data-anui-id={`${id}-title`} className="text-anui-title">{title}</Base.Title>
            {description && (
              <Base.Description data-anui-id={`${id}-description`} className="text-anui-text-muted">{description}</Base.Description>
            )}
          </div>
          {children && <div className="flex flex-col items-start gap-anui-lg">{children}</div>}
          {actions && <div className="flex justify-end gap-anui-sm">{actions}</div>}
          {/* Last in the Tab order, so that the content gets the focus first. */}
          <IconButton id={`${id}-close`} icon="x" label="Close" className="absolute top-anui-lg right-anui-lg" onClick={() => onOpenChange(false)} />
        </Base.Popup>
      </Base.Portal>
    </Base.Root>
  )
}
