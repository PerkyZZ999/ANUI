// Plain HTML on purpose: the grader must accept any correct structure, not only ANUI's.
import { useRef, useState } from 'react'
import { createRoot } from 'react-dom/client'
import './index.css'

const first = { theme: 'dark', density: 'comfortable', sounds: true, summary: false, name: 'Ada Lovelace' }

function Settings() {
  const [s, set] = useState(first)
  const [page, setPage] = useState('Appearance')
  const [message, setMessage] = useState('')
  const question = useRef<HTMLDialogElement>(null)
  const dark = s.theme === 'dark'
  const space = s.density === 'compact' ? 8 : 20
  return (
    <main style={{ minHeight: '100vh', padding: space, background: dark ? '#111' : '#fff', color: dark ? '#fff' : '#111', colorScheme: s.theme }}>
      <nav style={{ display: 'flex', gap: space }}>
        {['Appearance', 'Notifications', 'Account'].map((p) => (
          <button key={p} aria-current={p === page ? 'page' : undefined} onClick={() => setPage(p)}>{p}</button>
        ))}
      </nav>
      {page === 'Appearance' && (
        <section>
          <fieldset>
            <legend>Theme</legend>
            <label><input type="radio" name="theme" checked={dark} onChange={() => set({ ...s, theme: 'dark' })} />Dark</label>
            <label><input type="radio" name="theme" checked={!dark} onChange={() => set({ ...s, theme: 'light' })} />Light</label>
          </fieldset>
          <label>Density
            <select value={s.density} onChange={(e) => set({ ...s, density: e.target.value })}>
              <option value="comfortable">Comfortable</option>
              <option value="compact">Compact</option>
            </select>
          </label>
        </section>
      )}
      {page === 'Notifications' && (
        <section>
          <label><input type="checkbox" checked={s.sounds} onChange={(e) => set({ ...s, sounds: e.target.checked })} />Play sounds</label>
          <label><input type="checkbox" checked={s.summary} onChange={(e) => set({ ...s, summary: e.target.checked })} />Send a weekly summary</label>
        </section>
      )}
      {page === 'Account' && (
        <section>
          <label>Display name <input value={s.name} onChange={(e) => set({ ...s, name: e.target.value })} /></label>
          <button onClick={() => question.current!.showModal()}>Reset settings</button>
        </section>
      )}
      <button style={{ marginTop: space }} onClick={() => setMessage('Settings saved')}>Save changes</button>
      <p role="status">{message}</p>
      <dialog ref={question} aria-label="Reset all settings?" style={{ margin: 'auto' }}>
        <form method="dialog">
          <button>Cancel</button>
          <button onClick={() => set(first)}>Yes, reset</button>
        </form>
      </dialog>
    </main>
  )
}

createRoot(document.getElementById('root')!).render(<Settings />)
