import { useEffect, useState } from 'react'
import { createPortal } from 'react-dom'
import { Icon } from './icon.tsx'
import { IconButton } from './icon-button.tsx'

const kinds = {
  info: { icon: 'info', color: 'text-anui-accent-text' },
  success: { icon: 'check', color: 'text-anui-success-text' },
  danger: { icon: 'triangle-alert', color: 'text-anui-danger-text' },
} as const

export type ToastProps = {
  /** Stable ID, also used by ANUI to find the element. */
  id: string
  /** Text to show. Nothing is shown while it is empty. */
  message: string
  kind?: keyof typeof kinds
  /** Milliseconds until it closes. The time stops while the pointer or focus is on it. */
  duration?: number
  onDismiss: () => void
}

export function Toast({ id, message, kind = 'info', duration = 5000, onDismiss }: ToastProps) {
  const [held, setHeld] = useState(false)
  useEffect(() => {
    if (!message || held) return
    const timer = setTimeout(onDismiss, duration)
    return () => clearTimeout(timer)
  }, [message, held, duration, onDismiss])
  // The live region must exist before its content, or some screen readers stay silent.
  return createPortal(
    <div aria-live={kind === 'danger' ? 'assertive' : 'polite'} className="fixed right-anui-xl bottom-anui-xl z-50">
      {message && (
        <div
          id={id}
          data-anui-id={id}
          role={kind === 'danger' ? 'alert' : 'status'}
          onPointerEnter={() => setHeld(true)}
          onPointerLeave={() => setHeld(false)}
          onFocus={() => setHeld(true)}
          onBlur={() => setHeld(false)}
          className="flex max-w-96 items-center gap-anui-sm rounded-anui-lg border border-anui-border bg-anui-surface-raised py-anui-xs pr-anui-xs pl-anui-md font-anui-sans text-anui-body text-anui-text shadow-anui-overlay"
        >
          <Icon name={kinds[kind].icon} className={kinds[kind].color} />
          <span>{message}</span>
          <IconButton id={`${id}-dismiss`} icon="x" label="Dismiss" onClick={onDismiss} />
        </div>
      )}
    </div>,
    document.body,
  )
}
