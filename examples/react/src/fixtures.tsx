import { useCallback, useRef, useState, type ReactNode } from 'react'
import { Button } from './anui/button.tsx'
import { Card } from './anui/card.tsx'
import { Checkbox } from './anui/checkbox.tsx'
import { Dialog } from './anui/dialog.tsx'
import { IconButton } from './anui/icon-button.tsx'
import { Label } from './anui/label.tsx'
import { Select } from './anui/select.tsx'
import { Separator } from './anui/separator.tsx'
import { Sidebar } from './anui/sidebar.tsx'
import { Switch } from './anui/switch.tsx'
import { TextInput } from './anui/text-input.tsx'
import { Toast } from './anui/toast.tsx'
import { defects } from './defects.tsx'
import { Settings } from './settings.tsx'

const Status = ({ children }: { children: ReactNode }) => <p data-anui-id="status" role="status">{children}</p>
const nothing = () => {}

function ButtonFixture({ inert = false }) {
  const [count, setCount] = useState(0)
  return (
    <>
      <Status>{`Pressed ${count}`}</Status>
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
      <Status>{`Theme ${theme}`}</Status>
      <Button id="toggle" onClick={toggle}>Switch theme</Button>
    </>
  )
}

function IconButtonFixture() {
  const [count, setCount] = useState(0)
  return (
    <>
      <Status>{`Pressed ${count}`}</Status>
      <IconButton id="close" icon="x" label="Close" variant="secondary" onClick={() => setCount(count + 1)} />
      <IconButton id="off" icon="settings" label="Settings" disabled onClick={() => setCount(100)} />
    </>
  )
}

function LabelFixture() {
  const [name, setName] = useState('')
  const [sounds, setSounds] = useState(false)
  return (
    <>
      <Status>{`${name}, sounds ${sounds ? 'on' : 'off'}`}</Status>
      <Label id="name-label" htmlFor="name">Name</Label>
      <TextInput id="name" label="Name" value={name} onChange={(e) => setName(e.target.value)} />
      <Label id="sounds-label" htmlFor="sounds">Sounds</Label>
      <Switch id="sounds" label="Sounds" checked={sounds} onCheckedChange={setSounds} />
    </>
  )
}

function CheckboxFixture() {
  const [updates, setUpdates] = useState(false)
  return (
    <>
      <Status>{`Updates ${updates ? 'on' : 'off'}`}</Status>
      <Checkbox id="updates" label="Send updates" checked={updates} onCheckedChange={setUpdates} />
      <Checkbox id="locked" label="Required notices" checked disabled />
    </>
  )
}

function SwitchFixture() {
  const [sounds, setSounds] = useState(false)
  return (
    <>
      <Status>{`Sounds ${sounds ? 'on' : 'off'}`}</Status>
      <Switch id="sounds" label="Sounds" checked={sounds} onCheckedChange={setSounds} />
      <Switch id="locked" label="Security alerts" checked disabled />
    </>
  )
}

function TextInputFixture() {
  const [name, setName] = useState('')
  return (
    <>
      <Status>{`Hello ${name}`}</Status>
      <TextInput id="name" label="Name" placeholder="Your name" value={name} onChange={(e) => setName(e.target.value)} />
      <TextInput id="email" label="Email" value="ada" error="Enter a full address, such as ada@example.com" onChange={nothing} />
      <TextInput id="locked" label="Account" value="Fixed" disabled onChange={nothing} />
    </>
  )
}

const languages = [{ value: 'en', label: 'English' }, { value: 'fr', label: 'French' }, { value: 'de', label: 'German' }]

function SelectFixture() {
  const [language, setLanguage] = useState('en')
  return (
    <>
      <Status>{`Language ${language}`}</Status>
      <Select id="language" label="Language" options={languages} value={language} onValueChange={setLanguage} />
      <Select id="locked" label="Region" options={languages} value="en" disabled />
    </>
  )
}

// More options than fit in the window.
const years = Array.from({ length: 40 }, (_, i) => ({ value: `${2000 + i}`, label: `Year ${2000 + i}` }))

function SelectLongFixture() {
  const [year, setYear] = useState('2000')
  return (
    <>
      <Status>{`Year ${year}`}</Status>
      <Select id="year" label="Year" options={years} value={year} onValueChange={setYear} />
    </>
  )
}

function SeparatorFixture() {
  return (
    <>
      <Status>Above</Status>
      <Separator id="line" />
      <div className="flex h-10 gap-anui-lg">Left<Separator id="divider" orientation="vertical" />Right</div>
    </>
  )
}

function CardFixture() {
  const [count, setCount] = useState(0)
  return (
    <Card id="profile" title="Profile" className="self-stretch">
      <Status>{`Pressed ${count}`}</Status>
      <Button id="edit" onClick={() => setCount(count + 1)}>Edit</Button>
    </Card>
  )
}

const sections = [
  { value: 'look', label: 'Appearance', icon: 'palette' as const },
  { value: 'alerts', label: 'Notifications', icon: 'bell' as const },
  { value: 'account', label: 'Account', icon: 'user' as const },
]

function SidebarFixture() {
  const [section, setSection] = useState('look')
  return (
    <div className="flex flex-1 gap-anui-lg">
      <Sidebar id="nav" label="Settings sections" items={sections} value={section} onValueChange={setSection} />
      <div>
        <Status>{`Section ${section}`}</Status>
        <Button id="after">After</Button>
      </div>
    </div>
  )
}

function DialogFixture() {
  const [open, setOpen] = useState(false)
  const [status, setStatus] = useState('Waiting')
  const close = (result: string) => {
    setStatus(result)
    setOpen(false)
  }
  return (
    <>
      <Status>{status}</Status>
      <Button id="open" onClick={() => setOpen(true)}>Delete project</Button>
      <Dialog
        id="confirm"
        open={open}
        onOpenChange={() => close('Closed')}
        title="Delete project?"
        description="All 12 files are removed. This cannot be undone."
        actions={
          <>
            <Button id="cancel" onClick={() => close('Closed')}>Cancel</Button>
            <Button id="delete" variant="danger" onClick={() => close('Deleted')}>Delete</Button>
          </>
        }
      />
    </>
  )
}

// Taller than the window.
// The browser's own dialog, without an ID. It covers the controls behind it.
function DialogPlainFixture() {
  const dialog = useRef<HTMLDialogElement>(null)
  const close = () => dialog.current?.close()
  return (
    <>
      <Status>Two files</Status>
      <Button id="open" onClick={() => dialog.current?.showModal()}>Delete files</Button>
      <Button id="other">Rename</Button>
      <dialog ref={dialog} aria-label="Delete files?" className="fixed top-0 left-0 bg-anui-surface-raised p-anui-xl">
        <Button id="cancel" onClick={close}>Cancel</Button>
        <Button id="delete" variant="danger" onClick={close}>Delete</Button>
      </dialog>
    </>
  )
}

function DialogLongFixture() {
  const [open, setOpen] = useState(false)
  const [status, setStatus] = useState('Waiting')
  const accept = () => {
    setStatus('Accepted')
    setOpen(false)
  }
  return (
    <>
      <Status>{status}</Status>
      <Button id="open" onClick={() => setOpen(true)}>Read terms</Button>
      <Dialog id="terms" open={open} onOpenChange={setOpen} title="Terms" actions={<Button id="accept" onClick={accept}>Accept</Button>}>
        {Array.from({ length: 30 }, (_, i) => <p key={i} data-anui-id={`paragraph-${i + 1}`}>{`Paragraph ${i + 1}`}</p>)}
      </Dialog>
    </>
  )
}

// Text from users may look like markup. It must appear as typed.
const markup = '<b>Ada</b> &amp; co'

function PlainTextFixture() {
  const [checked, setChecked] = useState(false)
  return (
    <Card id="card" title={markup}>
      <Label id="label" htmlFor="field">{markup}</Label>
      <TextInput id="field" label="Name" value="" error={markup} onChange={nothing} />
      <Button id="button">{markup}</Button>
      <Checkbox id="box" label={markup} checked={checked} onCheckedChange={setChecked} />
    </Card>
  )
}

function ToastFixture({ text = 'Settings saved', duration = 3000 }) {
  const [message, setMessage] = useState('')
  const dismiss = useCallback(() => setMessage(''), [])
  return (
    <>
      <Button id="save" variant="primary" onClick={() => setMessage(text)}>Save</Button>
      <Toast id="saved" kind="success" message={message} duration={duration} onDismiss={dismiss} />
    </>
  )
}

export const fixtures: Record<string, () => ReactNode> = {
  button: () => <ButtonFixture />,
  // Same look without a handler: proves that the button scenario can fail.
  'button-inert': () => <ButtonFixture inert />,
  theme: () => <ThemeFixture />,
  'icon-button': () => <IconButtonFixture />,
  label: () => <LabelFixture />,
  checkbox: () => <CheckboxFixture />,
  switch: () => <SwitchFixture />,
  'text-input': () => <TextInputFixture />,
  select: () => <SelectFixture />,
  'select-long': () => <SelectLongFixture />,
  separator: () => <SeparatorFixture />,
  card: () => <CardFixture />,
  sidebar: () => <SidebarFixture />,
  dialog: () => <DialogFixture />,
  'dialog-long': () => <DialogLongFixture />,
  'dialog-plain': () => <DialogPlainFixture />,
  'plain-text': () => <PlainTextFixture />,
  // The scrolling area has no ID, and neither has half of its text.
  'scroll-area': () => (
    <>
      <div className="h-[100px] w-60 overflow-y-auto">
        <Button id="first">First</Button>
        {Array.from({ length: 12 }, (_, i) => <p key={i} data-anui-id={`line-${i + 1}`}>{`Line ${i + 1}`}</p>)}
        {Array.from({ length: 12 }, (_, i) => <p key={i}>More</p>)}
      </div>
      <Button id="after">After</Button>
    </>
  ),
  toast: () => <ToastFixture />,
  // The page itself scrolls.
  'scroll-page': () => (
    <main data-anui-id="root" className="min-h-screen bg-anui-canvas font-anui-sans text-anui-body text-anui-text">
      <Button id="first">First</Button>
      {Array.from({ length: 30 }, (_, i) => <p key={i} data-anui-id={`line-${i + 1}`}>{`Line ${i + 1}`}</p>)}
      <Status>Saved</Status>
    </main>
  ),
  // Wider than the window without a line break.
  // It must outlast the image and the accessibility rules, also on a busy computer.
  'toast-long': () => <ToastFixture duration={60_000} text={'Your settings are saved on this device. '.repeat(4).trim()} />,
  settings: () => <Settings />,
  ...defects,
}
