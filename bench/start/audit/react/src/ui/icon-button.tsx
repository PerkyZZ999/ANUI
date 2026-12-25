import { Icon, type IconName } from './icon.tsx'

export interface IconButtonProps {
  icon: IconName
  /** Says what the button does. Shown as a tooltip as well. */
  label?: string
  onClick: () => void
}

export const IconButton = ({ icon, label, onClick }: IconButtonProps) => (
  <button
    type="button"
    aria-label={label}
    title={label}
    onClick={onClick}
    className="grid size-8 place-items-center rounded border border-edge bg-page text-ink hover:bg-tint focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
  >
    <Icon name={icon} />
  </button>
)
