// The four repairs, as text replacements on the starting source.
import type { Target } from '../drivers/app.ts'

export const repair: Record<Target, { file: string; edits: [string, string][] }> = {
  react: {
    file: 'src/profile.tsx',
    edits: [
      ['mt-2 whitespace-nowrap', 'mt-2'],
      ['text-white outline-none"', 'text-white focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600"'],
      ["<button\n          onClick={() => setMessage('Profile deleted')}", "<button\n          aria-label=\"Delete profile\"\n          onClick={() => setMessage('Profile deleted')}"],
      ['text-gray-300', 'text-gray-600'],
    ],
  },
  qml: {
    file: 'Main.qml',
    edits: [
      ['until you choose to hide it."\n', 'until you choose to hide it."\n            width: root.width - 64\n            wrapMode: Text.Wrap\n'],
      ['radius: 4\n                    color: "#1d4ed8"', 'radius: 4\n                    color: "#1d4ed8"\n                    border.width: save.visualFocus ? 3 : 0\n                    border.color: "#111827"'],
      ['id: remove\n', 'id: remove\n\n                Accessible.name: "Delete profile"\n'],
      ['#d1d5db', '#4b5563'],
    ],
  },
  rune: {
    file: 'src/main.rs',
    edits: [
      ['.nowrap()', '.wrap()'],
      ['.focus_ring(0.0, 0.0, Color::TRANSPARENT)', '.focus_ring(2.0, 2.0, ring)'],
      ['.on_press(|s: &mut Profile| s.message = "Profile deleted".into())', '.label("Delete profile")\n    .on_press(|s: &mut Profile| s.message = "Profile deleted".into())'],
      ['0xd1d5db', '0x4b5563'],
    ],
  },
}
