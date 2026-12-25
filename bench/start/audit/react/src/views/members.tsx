import { useState } from 'react'
import type { ViewProps } from '../app.tsx'
import { type Member, members } from '../data.ts'
import { Hint } from '../ui/hint.tsx'
import { IconButton } from '../ui/icon-button.tsx'
import { Panel } from '../ui/panel.tsx'
import { Table } from '../ui/table.tsx'

/** What the button in a row does, by the status of the person. */
const NEXT: Record<string, { label: string; status: string; done: string }> = {
  active: { label: 'Suspend', status: 'suspended', done: 'is suspended' },
  suspended: { label: 'Restore', status: 'active', done: 'is active again' },
}

const capital = (text: string) => text.charAt(0).toUpperCase() + text.slice(1)

export function Members({ notify }: ViewProps) {
  const [list, setList] = useState(members)
  const advance = (m: Member) => {
    const next = NEXT[m.status]
    // An invitation that is not accepted yet can only be withdrawn.
    setList(next ? list.map((x) => (x === m ? { ...x, status: next.status } : x)) : list.filter((x) => x !== m))
    notify(`${m.name} ${next?.done ?? 'is no longer invited'}`)
  }
  return (
    <Panel flush>
      <Table
        rows={list}
        rowKey={(m) => m.email}
        inactive={(m) => m.status === 'suspended'}
        columns={[
          { title: 'Person', width: 246, cell: (m) => <><p>{m.name}</p><Hint>{m.email}</Hint></> },
          { title: 'Role', width: 116, cell: (m) => m.role },
          { title: 'Status', width: 126, cell: (m) => capital(m.status) },
          {
            title: 'Access', width: 86,
            cell: (m) => <IconButton icon={m.status === 'active' ? 'pause' : m.status === 'invited' ? 'close' : 'play'} label={NEXT[m.status] && `${NEXT[m.status]?.label} ${m.name}`} onClick={() => advance(m)} />,
          },
        ]}
      />
    </Panel>
  )
}
