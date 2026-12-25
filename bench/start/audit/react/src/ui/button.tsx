import type { ComponentProps } from 'react'

const TONES = {
  primary: 'border-transparent bg-accent text-white hover:bg-accent/90',
  secondary: 'border-edge bg-page text-ink hover:bg-tint',
  danger: 'border-transparent bg-danger text-white hover:bg-danger/90',
}

export interface ButtonProps extends ComponentProps<'button'> {
  tone?: keyof typeof TONES
}

export const Button = ({ tone = 'secondary', className = '', ...props }: ButtonProps) => (
  <button
    type="button"
    className={`inline-flex h-9 items-center justify-center rounded border px-4 font-medium focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent ${TONES[tone]} ${className}`}
    {...props}
  />
)
