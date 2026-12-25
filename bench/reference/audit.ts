// Two ways to repair the audit task, so that the grader is not made for one of them.
type Edits = { file: string; edits: [string, string][] }[]

const name: Edits[number] = {
  file: 'src/views/members.tsx',
  edits: [['label={NEXT[m.status] && `${NEXT[m.status]?.label} ${m.name}`}', "label={`${NEXT[m.status]?.label ?? 'Withdraw the invitation of'} ${m.name}`}"]],
}

export const audit: Record<'plain' | 'anui', Edits> = {
  plain: [
    { ...name, edits: [...name.edits, ['<Hint>{m.email}</Hint>', '<div className="whitespace-normal wrap-anywhere"><Hint>{m.email}</Hint></div>']] },
    { file: 'src/index.css', edits: [['--color-muted: #606c7a', '--color-muted: #4f5a67']] },
    { file: 'src/ui/table.tsx', edits: [["'opacity-70'", "'bg-tint'"]] },
    { file: 'src/views/projects.tsx', edits: [["'Owner', width: 168", "'Owner', width: 140"]] },
    { file: 'src/views/billing.tsx', edits: [['<Button onClick={() => notify(\'You now', '<Button className="focus-visible:outline-white" onClick={() => notify(\'You now']] },
    { file: 'src/ui/button.tsx', edits: [['focus-visible:outline-accent ${TONES', "${className.includes('outline-') ? '' : 'focus-visible:outline-accent'} ${TONES"]] },
    { file: 'src/ui/toolbar.tsx', edits: [['{actions.map(', '{actions.toSorted((a, b) => Number(!!a.main) - Number(!!b.main)).map('], [' style={{ order: a.main ? 1 : 0 }}', '']] },
    { file: 'src/ui/dialog.tsx', edits: [['overflow-hidden', 'overflow-auto']] },
    { file: 'src/app.tsx', edits: [['overflow-y-auto p-6', 'overflow-y-auto p-6 pb-24'], ['<Toast message={message} />', ''], ['        <h1', '        <Toast message={message} />\n        <h1']] },
    { file: 'src/ui/toast.tsx', edits: [['fixed right-6 bottom-6', ''], ['className="rounded', 'className="mb-4 rounded']] },
  ],
  anui: [
    { ...name, edits: [...name.edits, ["'Person', width: 246", "'Person', width: 296"], ["'Role', width: 116", "'Role', width: 96"], ["'Status', width: 126", "'Status', width: 104"], ["title: 'Access', width: 86", "title: 'Access', width: 78"]] },
    { file: 'src/ui/panel.tsx', edits: [['overflow-hidden', "${flush ? 'overflow-x-auto' : ''}"], ["accent: 'bg-accent text-white'", "accent: 'bg-accent text-white [&_button]:outline-white!'"], ["tint: 'bg-tint'", "tint: 'bg-tint [--color-muted:var(--color-ink)]'"]] },
    { file: 'src/ui/table.tsx', edits: [["'opacity-70'", "'italic'"]] },
    { file: 'src/ui/toolbar.tsx', edits: [[' style={{ order: a.main ? 1 : 0 }}', '']] },
    { file: 'src/ui/dialog.tsx', edits: [['overflow-hidden', 'open:flex flex-col'], ['className="mt-3"', 'tabIndex={0} className="mt-3 min-h-0 overflow-y-auto"']] },
    { file: 'src/ui/toast.tsx', edits: [['right-6 bottom-6', 'top-4 right-6'], ['px-4 py-3', 'px-3 py-1']] },
  ],
}
