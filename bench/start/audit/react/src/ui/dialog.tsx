import { type ReactNode, useEffect, useId, useRef } from 'react'
import { Button } from './button.tsx'

export interface DialogProps {
  title: string
  confirm: string
  onConfirm: () => void
  onClose: () => void
  children: ReactNode
}

/** A question that must be answered first. Mount it to open it. Escape means no. */
export function Dialog({ title, confirm, onConfirm, onClose, children }: DialogProps) {
  const ref = useRef<HTMLDialogElement>(null)
  const id = useId()
  useEffect(() => {
    const dialog = ref.current!
    dialog.showModal()
    return () => dialog.close()
  }, [])
  return (
    <dialog
      ref={ref}
      aria-labelledby={id}
      onCancel={(e) => {
        e.preventDefault()
        onClose()
      }}
      className="m-auto w-96 overflow-hidden rounded-lg border border-line bg-page p-6 text-ink backdrop:bg-ink/50"
    >
      <h2 id={id} tabIndex={-1} autoFocus className="text-lg font-semibold outline-none">
        {title}
      </h2>
      <div className="mt-3">{children}</div>
      <div className="mt-6 flex justify-end gap-2">
        <Button onClick={onClose}>Cancel</Button>
        <Button tone="danger" onClick={onConfirm}>
          {confirm}
        </Button>
      </div>
    </dialog>
  )
}
