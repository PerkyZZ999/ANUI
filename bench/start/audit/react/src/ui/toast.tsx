/** Says what has happened. The region is always there, so that screen readers notice a change. */
export const Toast = ({ message }: { message: string }) => (
  <div role="status" className="fixed right-6 bottom-6">
    {message && <p className="rounded bg-ink px-4 py-3 text-white shadow-lg">{message}</p>}
  </div>
)
