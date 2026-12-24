import { useState } from 'react'
import { createRoot } from 'react-dom/client'
import { Button } from './anui/button.tsx'
import { Card } from './anui/card.tsx'
import { Checkbox } from './anui/checkbox.tsx'
import './index.css'

function Release() {
  const [notify, setNotify] = useState(true)
  const [message, setMessage] = useState('')
  return (
    <main className="h-screen bg-anui-canvas p-anui-xl text-anui-body text-anui-text">
      <Card id="release" title="Release 2.4">
        <Checkbox id="notify" label="Notify everyone" checked={notify} onCheckedChange={setNotify} />
        <div className="flex gap-anui-sm">
          <Button id="publish" variant="primary" onClick={() => setMessage('Published')}>Publish</Button>
          <Button id="preview" onClick={() => setMessage('Preview opened')}>Preview</Button>
        </div>
        <p role="status">{message}</p>
      </Card>
    </main>
  )
}

createRoot(document.getElementById('root')!).render(<Release />)
