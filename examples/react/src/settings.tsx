import { useCallback, useState } from 'react'
import { initialState, SettingsView, type SettingsHandlers, type SettingsState } from './anui/settings-view.tsx'

// This file is yours: ANUI created it once and never changes it.
const handlers: SettingsHandlers = {
  save(state) {
    console.info('save', state)
  },
  reset(state) {
    console.info('reset', state)
  },
}

export function Settings() {
  const [state, setState] = useState(initialState)
  const update = useCallback((change: Partial<SettingsState>) => setState((s) => ({ ...s, ...change })), [])
  return <SettingsView state={state} update={update} handlers={handlers} />
}
