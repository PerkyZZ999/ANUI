import { createRoot } from 'react-dom/client'
import { useState } from 'react'
import './app.css'
const q = new URLSearchParams(location.search)
document.documentElement.dataset.theme = q.get('theme') ?? 'dark'
function App() {
  const [saved, setSaved] = useState(false)
  return <main data-anui-id="root" className="flex h-screen items-center justify-center bg-canvas text-fg">
    <section data-anui-id="card" aria-label="Preferences" className="flex w-80 flex-col gap-4 rounded-lg bg-surface p-4">
      <h1 data-anui-id="title" className="text-lg">Preferences</h1>
      <p data-anui-id="status" role="status" className={q.has('defect') ? 'whitespace-nowrap' : ''}>{q.has('defect') ? 'Unsaved changes in appearance, notifications and keyboard shortcuts' : saved ? 'Saved' : 'Unsaved changes'}</p>
      <button data-anui-id="save" onClick={() => setSaved(true)} className="h-9 rounded-md bg-accent px-3 text-on-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent">Save changes</button>
    </section></main>
}
createRoot(document.getElementById('root')!).render(<App />)
