import type { ReactNode } from 'react'

/** Text that explains or adds something, and is less important than what is around it. */
export const Hint = ({ id, children }: { id?: string; children: ReactNode }) => (
  <p id={id} className="text-muted">
    {children}
  </p>
)
