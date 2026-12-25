import { createRoot } from 'react-dom/client'
import './app.css'
import { fixtures } from './fixtures.tsx'

const query = new URLSearchParams(location.search)
document.documentElement.dataset.theme = query.get('theme') ?? 'dark'
const Fixture = fixtures[query.get('fixture') ?? 'button']
const root = createRoot(document.getElementById('root')!)
// These two are whole pages.
if (['settings', 'scroll-page'].includes(query.get('fixture') ?? '') && Fixture) root.render(<Fixture />)
else root.render(
  <main data-anui-id="root" className="flex h-screen flex-col items-start gap-anui-lg bg-anui-canvas p-anui-xl font-anui-sans text-anui-body text-anui-text">
    {Fixture ? <Fixture /> : 'Unknown fixture'}
  </main>,
)
