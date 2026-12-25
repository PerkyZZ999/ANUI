import { useState, type ReactNode } from 'react'
import { Button } from './anui/button.tsx'
import { Card } from './anui/card.tsx'

// Faults on purpose, one per check. `anui validate` must find each of them.
const long = 'Unsaved changes in appearance, notifications, keyboard shortcuts, connected accounts and privacy'

// The fault is only in the view behind the button.
function FocusLater() {
  const [open, setOpen] = useState(false)
  if (!open) return <Button id="open" onClick={() => setOpen(true)}>Edit</Button>
  return (
    <div className="flex flex-row-reverse justify-end gap-anui-lg">
      <Button id="read-last">Save</Button>
      <Button id="culprit">Cancel</Button>
    </div>
  )
}

export const defects: Record<string, () => ReactNode> = {
  'defect-overflow': () => (
    <Card id="card" title="Preferences" className="w-80">
      <p data-anui-id="culprit" className="whitespace-nowrap">{long}</p>
    </Card>
  ),
  'defect-clipping': () => <p data-anui-id="culprit" className="w-40 truncate">{long}</p>,
  'defect-overlap': () => (
    <div className="flex">
      <Button id="first">First action</Button>
      <Button id="culprit" className="-ml-10">Second action</Button>
    </div>
  ),
  'defect-contrast': () => <p data-anui-id="culprit" className="text-anui-control-border">Last saved an hour ago</p>,
  'defect-name': () => <button data-anui-id="culprit" className="size-9 rounded-anui-md bg-anui-accent" />,
  'defect-focus-order': () => (
    <div className="flex flex-col-reverse items-start gap-anui-lg">
      <Button id="read-last">Continue</Button>
      <Button id="culprit">Back</Button>
    </div>
  ),
  'defect-focus-later': () => <FocusLater />,
  'defect-focus-visible': () => (
    <div className="flex gap-anui-lg">
      <Button id="fine">Fine</Button>
      <button data-anui-id="culprit" className="h-9 rounded-anui-md bg-anui-accent px-anui-lg text-anui-on-accent outline-none">No ring</button>
    </div>
  ),
  'defect-message': () => (
    <div className="relative">
      <Button id="save">Save changes</Button>
      <p data-anui-id="culprit" role="status" className="absolute top-anui-md left-anui-md rounded-anui-md bg-anui-surface-raised p-anui-sm">Saved</p>
    </div>
  ),
  // The scrolling area has no ID. The end of the line is lost beside it.
  'defect-scroll-wide': () => (
    <div role="group" aria-label="Section" tabIndex={0} className="h-15 w-40 overflow-x-hidden overflow-y-auto">
      <p data-anui-id="culprit" className="h-50 whitespace-nowrap">Connected accounts and privacy settings</p>
    </div>
  ),
  'defect-tokens': () => <p data-anui-id="culprit" className="text-[15px] text-[#ffc0cb]">Off the palette</p>,
}
