import { Button } from './button.tsx'

export interface Action {
  label: string
  main?: boolean
  run: () => void
}

/** Actions for a whole view. The main one stands at the end, where the eye stops. */
export const Toolbar = ({ actions }: { actions: Action[] }) => (
  <div role="group" aria-label="Actions" className="mb-4 flex justify-end gap-2">
    {actions.map((a) => (
      <Button key={a.label} tone={a.main ? 'primary' : 'secondary'} onClick={a.run} style={{ order: a.main ? 1 : 0 }}>
        {a.label}
      </Button>
    ))}
  </div>
)
