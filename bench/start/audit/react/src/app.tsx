import { type ReactNode, useState } from 'react'
import { Icon, type IconName } from './ui/icon.tsx'
import { Toast } from './ui/toast.tsx'
import { Billing } from './views/billing.tsx'
import { Members } from './views/members.tsx'
import { Projects } from './views/projects.tsx'
import { Workspace } from './views/workspace.tsx'

export interface ViewProps {
  /** Tell the person what has happened. */
  notify: (message: string) => void
}

const VIEWS: { name: string; icon: IconName; render: (props: ViewProps) => ReactNode }[] = [
  { name: 'Members', icon: 'people', render: (p) => <Members {...p} /> },
  { name: 'Projects', icon: 'folder', render: (p) => <Projects {...p} /> },
  { name: 'Billing', icon: 'card', render: (p) => <Billing {...p} /> },
  { name: 'Workspace', icon: 'gear', render: (p) => <Workspace {...p} /> },
]

export function App() {
  const [current, setCurrent] = useState('Members')
  const [message, setMessage] = useState('')
  const view = VIEWS.find((v) => v.name === current)!
  return (
    <div className="flex h-screen bg-page font-sans text-sm text-ink">
      <nav aria-label="Main" className="w-44 shrink-0 border-r border-line p-3">
        <p className="px-3 py-2 font-semibold">Northwind</p>
        <ul className="mt-2 space-y-1">
          {VIEWS.map((v) => (
            <li key={v.name}>
              <button
                aria-current={v.name === current ? 'page' : undefined}
                onClick={() => {
                  setCurrent(v.name)
                  setMessage('')
                }}
                className="flex h-9 w-full items-center gap-2 rounded px-3 focus-visible:outline-2 focus-visible:outline-accent aria-[current=page]:bg-tint aria-[current=page]:font-medium"
              >
                <Icon name={v.icon} />
                {v.name}
              </button>
            </li>
          ))}
        </ul>
      </nav>
      <main className="min-w-0 flex-1 overflow-y-auto p-6">
        <h1 className="mb-4 text-xl font-semibold">{view.name}</h1>
        {view.render({ notify: setMessage })}
      </main>
      <Toast message={message} />
    </div>
  )
}
