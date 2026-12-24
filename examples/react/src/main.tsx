import { useState, type ReactNode } from 'react'
import { createRoot } from 'react-dom/client'
import { Button } from './anui/button.tsx'
import './app.css'

function ButtonFixture({ inert = false }) {
  const [count, setCount] = useState(0)
  return (
    <>
      <p data-anui-id="status" role="status">Pressed {count}</p>
      <Button id="save" variant="primary" onClick={inert ? undefined : () => setCount(count + 1)}>Save</Button>
    </>
  )
}

function ThemeFixture() {
  const [theme, setTheme] = useState(document.documentElement.dataset.theme ?? 'dark')
  const toggle = () => {
    const next = theme === 'dark' ? 'light' : 'dark'
    document.documentElement.dataset.theme = next
    setTheme(next)
  }
  return (
    <>
      <p data-anui-id="status" role="status">Theme {theme}</p>
      <Button id="toggle" onClick={toggle}>Switch theme</Button>
    </>
  )
}

const fixtures: Record<string, () => ReactNode> = {
  button: () => <ButtonFixture />,
  // Same look without a handler: proves that the button scenario can fail.
  'button-inert': () => <ButtonFixture inert />,
  theme: () => <ThemeFixture />,
}

const query = new URLSearchParams(location.search)
document.documentElement.dataset.theme = query.get('theme') ?? 'dark'
const Fixture = fixtures[query.get('fixture') ?? 'button']
createRoot(document.getElementById('root')!).render(
  <main data-anui-id="root" className="flex h-screen flex-col items-start gap-anui-lg bg-anui-canvas p-anui-xl font-anui-sans text-anui-body text-anui-text">
    {Fixture ? <Fixture /> : 'Unknown fixture'}
  </main>,
)
