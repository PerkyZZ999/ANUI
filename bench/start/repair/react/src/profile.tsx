import { useState } from 'react'

export function Profile() {
  const [name, setName] = useState('Ada Lovelace')
  const [message, setMessage] = useState('')
  return (
    <main className="h-screen bg-white p-8 font-sans text-sm text-gray-900">
      <h1 className="text-xl font-semibold">Profile</h1>
      <p className="mt-2 whitespace-nowrap">Your profile is visible to everyone in the workspace, including guests who were invited to a single project, until you choose to hide it.</p>
      <label htmlFor="name" className="mt-6 block font-medium">Display name</label>
      <input
        id="name"
        value={name}
        onChange={(e) => setName(e.target.value)}
        className="mt-1 h-9 w-72 rounded border border-gray-500 px-3 focus-visible:outline-2 focus-visible:outline-blue-600"
      />
      <div className="mt-6 flex gap-3">
        <button
          onClick={() => setMessage('Profile saved')}
          className="h-9 rounded bg-blue-700 px-4 text-white outline-none"
        >
          Save profile
        </button>
        <button
          onClick={() => setMessage('Profile deleted')}
          className="grid size-9 place-items-center rounded border border-gray-500 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600"
        >
          <svg viewBox="0 0 16 16" className="size-4 fill-none stroke-current"><path d="M3 4h10M6 4V2h4v2M4 4l1 10h6l1-10" /></svg>
        </button>
      </div>
      <p className="mt-4 text-gray-300">Last saved an hour ago</p>
      <p role="status" className="mt-4">{message}</p>
    </main>
  )
}
