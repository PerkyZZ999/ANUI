import { useState, type ReactNode } from 'react'
import { createRoot } from 'react-dom/client'
import './app.css'
import { Button } from './button.tsx'

function ButtonFixture({ inert = false }) {
  const [count, setCount] = useState(0)
  return (
    <>
      <p data-anui-id="status" role="status">Pressed {count}</p>
      <Button id="save" onClick={inert ? undefined : () => setCount(count + 1)}>Save</Button>
    </>
  )
}

const fixtures: Record<string, () => ReactNode> = {
  button: ButtonFixture,
  // Same look without a handler: proves that the button scenario can fail.
  'button-inert': () => <ButtonFixture inert />,
}

const Fixture = fixtures[new URLSearchParams(location.search).get('fixture') ?? 'button']
createRoot(document.getElementById('root')!).render(
  <main data-anui-id="root" className="flex h-screen flex-col items-start gap-4 p-6">{Fixture ? <Fixture /> : 'Unknown fixture'}</main>,
)
