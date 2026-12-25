import type { ViewProps } from '../app.tsx'
import { Button } from '../ui/button.tsx'
import { Hint } from '../ui/hint.tsx'
import { Panel } from '../ui/panel.tsx'

const usage = [
  { what: 'Seats', amount: '7 of 10', note: 'Guests do not count' },
  { what: 'Storage', amount: '41 of 100 GB', note: 'Measured every night' },
]

export const Billing = ({ notify }: ViewProps) => (
  <div className="space-y-4">
    <Panel tone="accent">
      <div className="flex items-center justify-between gap-4">
        <div>
          <h2 className="font-semibold">Pay yearly</h2>
          <p>Two months are free when you pay for a whole year.</p>
        </div>
        <Button onClick={() => notify('You now pay yearly')}>Switch to yearly</Button>
      </div>
    </Panel>
    <div className="grid grid-cols-2 gap-4">
      {usage.map((u) => (
        <Panel key={u.what} tone="tint">
          <h2 className="font-semibold">{u.what}</h2>
          <p className="my-1 text-xl">{u.amount}</p>
          <Hint>{u.note}</Hint>
        </Panel>
      ))}
    </div>
    <Panel>
      <h2 className="font-semibold">Next invoice</h2>
      <p className="my-1 text-xl">€84.00</p>
      <Hint>Due on 1 February 2027</Hint>
      <div className="mt-4">
        <Button onClick={() => notify('Invoice sent')}>Send a copy</Button>
      </div>
    </Panel>
  </div>
)
