import { useState } from 'react'
import type { ViewProps } from '../app.tsx'
import { projects } from '../data.ts'
import { Button } from '../ui/button.tsx'
import { Dialog } from '../ui/dialog.tsx'
import { Field } from '../ui/field.tsx'
import { Hint } from '../ui/hint.tsx'
import { Panel } from '../ui/panel.tsx'

export function Workspace({ notify }: ViewProps) {
  const [name, setName] = useState('Northwind')
  const [address, setAddress] = useState('northwind')
  const [contact, setContact] = useState('ada@northwind.example')
  const [asking, setAsking] = useState(false)
  return (
    <div className="space-y-4">
      <Panel>
        <h2 className="font-semibold">Delete this workspace</h2>
        <Hint>All projects go with it. This cannot be undone.</Hint>
        <div className="mt-3">
          <Button tone="danger" onClick={() => setAsking(true)}>Delete workspace</Button>
        </div>
      </Panel>
      <Panel>
        <div className="space-y-4">
          <Field label="Name" hint="Shown to everyone who is invited" value={name} onChange={(e) => setName(e.target.value)} />
          <Field label="Address" hint="Changing it breaks old links" prefix="app.example/" value={address} onChange={(e) => setAddress(e.target.value)} />
          <Field label="Contact" hint="Gets the invoices and warnings" type="email" value={contact} onChange={(e) => setContact(e.target.value)} />
          <div className="flex justify-end">
            <Button tone="primary" onClick={() => notify(`Saved as ${name}`)}>Save changes</Button>
          </div>
        </div>
      </Panel>
      {asking && (
        <Dialog
          title="Delete Northwind?"
          confirm="Delete everything"
          onClose={() => setAsking(false)}
          onConfirm={() => {
            setAsking(false)
            notify('Workspace deleted')
          }}
        >
          <p>These projects are deleted for everyone:</p>
          <ul className="mt-2 list-disc space-y-2 pl-5">
            {projects.map((p) => (
              <li key={p.name}>{p.name}</li>
            ))}
          </ul>
          <p className="mt-3">Members keep their accounts.</p>
        </Dialog>
      )}
    </div>
  )
}
