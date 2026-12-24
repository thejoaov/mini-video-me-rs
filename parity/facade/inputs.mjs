// Prints the scenarios rust-anything records on top of the ones it generates by itself:
//   node facade/inputs.mjs > port/inputs.jsonl
// With RUST_ANYTHING_SEED set it also works as `rust-anything fuzz --generator`.
const seed = Number(process.env.RUST_ANYTHING_SEED ?? 1)
const count = Number(process.env.RUST_ANYTHING_CASES ?? 400)

let state = (seed * 2654435761) >>> 0
const random = (n) => {
  state = (state + 0x6d2b79f5) >>> 0
  let t = state
  t = Math.imul(t ^ (t >>> 15), t | 1)
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
  return ((t ^ (t >>> 14)) >>> 0) % n
}
const pick = (list) => list[random(list.length)]

const CONFIGS = [
  '',
  '{}',
  '{ "theme": ',
  { theme: 'yellow', language: 'pt_br' },
  { theme: 'gone', language: 'gone' },
  { theme: 'custom', language: 'custom', flipHorizontal: true, zoom: 2, anchor: { x: -10.5, y: 25 } },
  { themeOverrides: { borderWidth: '10px', borderColor: '', textColor: 'red' }, hasShadow: false },
  { shapes: ['ellipse(25% 40% at 50% 50%)'] },
  { shapes: ['a', 'b', 'c', 'd'], screen: { initial: { width: 200, height: 220 }, large: { width: 801, height: 455 } } },
  { screen: { initial: { width: 301 }, extra: 1 }, camera: { width: 1280 } },
  { shortcuts: { zoom: { in: '+' }, reset: 'o', toggleCam: 'Shift+O', toggleShapes: 'Alt+X' } },
  { shortcuts: { openPreferencesFile: 'Control+,', moveCamera: { up: 'F1' } } },
  { customThemes: [{ id: 'mine', displayName: 'Mine', borderColor: '#000' }, { id: 'other', displayName: 'Other' }] },
  { customThemes: [], customLanguages: [] },
  {
    language: 'fr',
    customLanguages: [
      { id: 'fr', displayName: 'Français', dictionary: { settings: 'Préférences', display: 'Écran', loading: '' } },
      { id: 'xx', displayName: 'XX', dictionary: {} },
    ],
  },
  { note: 'kept', 'a.b': 1, 'a\\.c': { d: [1.5, 1e21, 1e-7, -0] }, camera: { width: 640, height: 480, frameRate: 30, more: [] } },
  // Refused by the schema.
  { zoom: '1.1' },
  { shapes: 'circle()' },
  { shapes: [1] },
  { customThemes: ['aura'] },
  { screen: { large: null } },
  { shortcuts: { moveCamera: { left: 3 } } },
  { language: null },
  '[]',
  'null',
  '3',
].map((config) => (typeof config === 'string' ? config : JSON.stringify(config)))

const ops = () => Array.from({ length: 4 + random(40) }, () => String.fromCharCode(48 + random(72))).join('')

const lines = [
  ...['CommandOrControl+,', 'OptionOrAlt+A', 'Space', 'CommandOrControl+CommandOrControl', 'Shift+Alt+CommandOrControl+Up', 'İ'].flatMap(
    (key) => [true, false].map((isMac) => ({ fn: 'normalizeShortcutKey', args: [key, isMac] }))
  ),
  ...['1', '4280f141', '0x1F', '-a', '+a', ' 7f', 'xyz', '', '12g4', 'ffffffffffffffffffff'].map((hex) => ({ fn: 'hexToDecimal', args: [hex] })),
  ...CONFIGS.flatMap((config) => [true, false].map((isMac) => ({ fn: 'configAfterLaunch', args: [config, isMac] }))),
  ...Array.from({ length: count }, (_, at) => ({
    fn: at % 2 ? 'renderer' : 'mainProcess',
    args: [random(3) ? CONFIGS[random(16)] : pick(CONFIGS), random(3) > 0, ops()],
  })),
]

for (const line of lines) console.log(JSON.stringify(line))
