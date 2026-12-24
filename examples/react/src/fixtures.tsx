import { useState, type ReactNode } from 'react'
import { Button } from './anui/button.tsx'
import { Checkbox } from './anui/checkbox.tsx'
import { IconButton } from './anui/icon-button.tsx'
import { Label } from './anui/label.tsx'
import { Select } from './anui/select.tsx'
import { Switch } from './anui/switch.tsx'
import { TextInput } from './anui/text-input.tsx'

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
}
