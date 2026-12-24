// Runs the original main process, whole, on a fake Electron and logs everything it does.
import { mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

import { DEVICES, evaluate, reader, virtualClock } from './shared.mjs'

const nodeRequire = createRequire(import.meta.url)

const display = (id, x, y, width, height, menuBar) => ({
  id,
  bounds: { x, y, width, height },
  size: { width, height },
  workArea: { x, y: y + menuBar, width, height: height - menuBar },
})

/** Monitor arrangements a scenario can start with; the primary display comes first. */
export const LAYOUTS = [
  [display(1, 0, 0, 1512, 982, 38)],
  [display(1, 0, 0, 1512, 982, 38), display(3, 1512, -98, 1920, 1080, 25)],
  [display(2, 0, 0, 1920, 1080, 25), display(1, -1512, 98, 1512, 982, 38), display(27, 1920, 0, 2560, 1440, 25)],
]

/** What `system_profiler` says about them. Display 27 is missing: the original falls back to its id. */
const SYSTEM_PROFILER = JSON.stringify({
  SPDisplaysDataType: [
    {
      _name: 'Apple M1',
      spdisplays_ndrvs: [
        { _name: 'Color LCD', _spdisplays_displayID: '1', _spdisplays_pixels: '3024 x 1964' },
        { _name: 'LF24T35', _spdisplays_displayID: '3', _spdisplays_pixels: '1920 x 1080' },
        { _name: 'DELL U2720Q', _spdisplays_displayID: '2', _spdisplays_pixels: '3840 x 2160' },
      ],
    },
  ],
})

const distance = ({ bounds }, { x, y }) => {
  const dx = Math.max(bounds.x - x, 0, x - (bounds.x + bounds.width - 1))
  const dy = Math.max(bounds.y - y, 0, y - (bounds.y + bounds.height - 1))
  return dx * dx + dy * dy
}

const overlap = (a, b) =>
  Math.max(0, Math.min(a.x + a.width, b.x + b.width) - Math.max(a.x, b.x)) *
  Math.max(0, Math.min(a.y + a.height, b.y + b.height) - Math.max(a.y, b.y))

/** The port gave the messages for the page shorter names; these are the same messages. */
const MESSAGES = {
  'devices: get-video-inputs': 'list-cameras',
  'devices: when-video-inputs-changes': 'use-camera',
  'themes: update': 'set-theme',
  'languages: update': 'set-language',
}

/** Electron's names for the kinds of menu item, and the port's. */
const KINDS = { normal: 'button', separator: 'line', checkbox: 'choice', submenu: 'submenu' }

function describeMenu(items) {
  return items.map((item) => {
    // Electron shows a missing label as a blank one.
    const out = { label: String(item.label ?? ''), type: KINDS[item.type ?? (item.submenu ? 'submenu' : 'normal')] }
    out.enabled = item.enabled ?? true
    out.checked = item.checked ?? false
    out.accelerator = item.accelerator ?? null
    out.icon = Boolean(item.icon)
    out.role = item.role ?? null
    out.submenu = item.submenu ? describeMenu(item.submenu) : null
    return out
  })
}

const clickable = (items) =>
  items.flatMap((item) =>
    item.enabled === false ? [] : item.submenu ? clickable(item.submenu) : item.click ? [item] : []
  )

export async function runMain(config, isMac, ops) {
  const cwd = mkdtempSync(join(tmpdir(), 'mvm-parity-'))
  const file = join(cwd, 'config.json')
  const input = reader(ops)
  const clock = virtualClock()
  const layout = LAYOUTS[input.next(LAYOUTS.length)]
  const log = []
  const note = (...entry) => log.push(entry)

  if (config !== null) writeFileSync(file, config)

  let dialogAnswer = 0
  let menu = []
  let bounds
  let onStoreFileChange = () => {}
  const shortcuts = new Map()
  const ipc = new Map()
  const windowEvents = new Map()

  class BrowserWindow {
    static getAllWindows = () => []

    constructor(options) {
      note('createWindow', { hasShadow: options.hasShadow, width: options.width, height: options.height })
      const area = layout[0].bounds
      bounds = {
        x: Math.round(area.x + (area.width - options.width) / 2),
        y: Math.round(area.y + (area.height - options.height) / 2),
        width: options.width,
        height: options.height,
      }
    }

    webContents = { send: (channel, ...args) => note('send', MESSAGES[channel], ...args) }
    loadFile = () => {}
    destroy = () => {}
    on = (event, fn) => windowEvents.set(event, fn)
    getBounds = () => ({ ...bounds })
    // How the window is dressed never changes, so there is nothing to compare: see desktop.rs.
    setWindowButtonVisibility = () => {}
    setAlwaysOnTop = () => {}
    setVisibleOnAllWorkspaces = () => {}
    setMaximumSize = (width, height) => note('setMaximumSize', width, height)
    hide = () => note('hide')
    show = () => note('show')

    setPosition = (x, y) => {
      note('setPosition', x, y)
      Object.assign(bounds, { x, y })
    }

    setBounds = (next, animate = false) => {
      Object.assign(bounds, next)
      note('setBounds', { ...bounds }, animate)
    }
  }

  class Tray {
    setToolTip = () => {}
    on = () => {}
    isDestroyed = () => false
    setContextMenu = (items) => {
      menu = items
      note('setMenu', describeMenu(items))
    }
  }

  const electron = {
    BrowserWindow,
    Tray,
    Menu: { buildFromTemplate: (template) => template },
    nativeImage: { createFromPath: () => ({}) },
    ipcMain: { on: (channel, fn) => ipc.set(channel, fn), handle: () => {} },
    shell: { openPath: () => note('openPreferencesFile') },
    globalShortcut: {
      register: (accelerator, fn) => {
        note('registerShortcut', accelerator)
        shortcuts.set(shortcuts.size, fn)
      },
    },
    dialog: {
      showMessageBox: async (_window, options) => {
        note('confirm', options.message, options.buttons)
        return { response: dialogAnswer }
      },
    },
    screen: {
      getAllDisplays: () => layout,
      getDisplayMatching: (rect) =>
        layout.reduce((best, it) => (overlap(it.bounds, rect) > overlap(best.bounds, rect) ? it : best)),
      getDisplayNearestPoint: (point) =>
        layout.reduce((best, it) => (distance(it, point) < distance(best, point) ? it : best)),
    },
    app: {
      requestSingleInstanceLock: () => true,
      whenReady: async () => {},
      on: () => {},
      quit: () => note('quit'),
      relaunch: () => note('relaunch'),
      exit: () => note('exit'),
      getPath: () => cwd,
      getVersion: () => '4.0.2',
      disableHardwareAcceleration: () => {},
      commandLine: { appendSwitch: () => {} },
      dock: { show: () => {} },
    },
  }

  const modules = {
    electron,
    'electron-devtools-installer': {},
    child_process: { execSync: () => SYSTEM_PROFILER },
    chokidar: { watch: () => ({ on: (_event, fn) => (onStoreFileChange = fn) }) },
  }

  const require = (name) => modules[name] ?? nodeRequire(name)
  require.cache = {}

  // The real watcher sees every rewrite of the file, so the fake one compares inodes: the store
  // replaces the file atomically each time it saves.
  const inode = () => statSync(file, { throwIfNoEntry: false })?.ino
  let failure

  const catchFailure = (error) => (failure ??= error)
  process.on('unhandledRejection', catchFailure)

  try {
    evaluate('main', {
      require,
      setTimeout: clock.setTimeout,
      process: { platform: isMac ? 'darwin' : 'win32', env: {}, versions: { electron: '18.2.0' }, type: 'browser', cwd: () => cwd, on: () => {} },
    })
    await clock.advance(0)
    if (failure) throw failure

    let seen = inode()

    while (!input.done()) {
      const op = input.next(12)
      note('op', op)

      if (op < 6) {
        shortcuts.get(op)()
      } else if (op === 6) {
        ipc.get('windows: toggle-size')({})
      } else if (op === 7) {
        ipc.get('devices: get-video-inputs')({}, DEVICES.slice(0, input.next(4)))
      } else if (op === 8) {
        ipc.get('devices: get-active-video-input-id')({}, [null, ...DEVICES.map(({ id }) => id)][input.next(4)])
      } else if (op === 9) {
        const { bounds: area } = layout[input.next(layout.length)]
        Object.assign(bounds, { x: area.x + input.next(5) * 100, y: area.y + input.next(5) * 100 })
        windowEvents.get('moved')()
      } else if (op === 10) {
        const items = clickable(menu)
        const item = items[input.next(items.length)]
        dialogAnswer = input.next(2)
        note('click', String(item.label ?? ''))
        item.click()
      } else {
        await clock.advance(400)
      }

      await clock.advance(0)
      if (failure) throw failure

      if (inode() !== seen) {
        seen = inode()
        note('stored', JSON.parse(readFileSync(file, 'utf8')))
        onStoreFileChange()
      }
    }

    return { log, file: readFileSync(file, 'utf8') }
  } finally {
    process.off('unhandledRejection', catchFailure)
    rmSync(cwd, { recursive: true, force: true })
  }
}
