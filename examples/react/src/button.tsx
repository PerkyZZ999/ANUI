import type { ComponentProps } from 'react'

export function Button({ id, ...props }: ComponentProps<'button'> & { id: string }) {
  return (
    <button
      type="button"
      data-anui-id={id}
      className="h-9 rounded-md bg-[#4169e1] px-4 font-medium text-white outline-offset-2 focus-visible:outline-2 focus-visible:outline-[#4169e1]"
      {...props}
    />
  )
}
