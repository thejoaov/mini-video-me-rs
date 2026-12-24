// Runs the original renderer, whole, on React + jsdom with fake cameras and a virtual clock.
import { JSDOM } from 'jsdom'

import { DEVICES, evaluate, reader, virtualClock } from './shared.mjs'

const THEMES = ['aura', 'borderless', 'default', 'yellow', 'custom', 'nope']
const LANGUAGES = ['default', 'pt_br', 'es', 'custom', 'nope']

const KEYS = [
  { key: 'ArrowUp', code: 'ArrowUp' },
  { key: 'ArrowDown', code: 'ArrowDown' },
  { key: 'ArrowLeft', code: 'ArrowLeft' },
  { key: 'ArrowRight', code: 'ArrowRight' },
  { key: '=', code: 'Equal' },
  { key: '-', code: 'Minus' },
  { key: '/', code: 'Slash' },
  { key: 'o', code: 'KeyO' },
  { key: 'O', code: 'KeyO' },
  { key: 'O', code: 'KeyO', shiftKey: true },
  { key: 'r', code: 'KeyR' },
  { key: 'Backspace', code: 'Backspace' },
  { key: ' ', code: 'Space' },
  { key: ',', code: 'Comma', metaKey: true },
  { key: ',', code: 'Comma', ctrlKey: true },
  { key: 'Meta', code: 'MetaLeft', metaKey: true },
  { key: 'x', code: 'KeyX', altKey: true },
]

export async function runRenderer(config, isMac, ops) {
  const input = reader(ops)
  const clock = virtualClock()
  const log = []
  const note = (...entry) => log.push(entry)
  const listeners = {}

  let plugged = DEVICES.slice(0, input.next(4))
  let busy = false

  const dom = new JSDOM('<!DOCTYPE html><html><body><app></app></body></html>', { url: 'file:///app/index.html#/main' })
  const { window } = dom
  const { document } = window

  const mediaDevices = {
    ondevicechange: null,
    enumerateDevices: async () => plugged.map(({ id, label }) => ({ kind: 'videoinput', deviceId: id, label })),
    getUserMedia: async ({ video }) => {
      note('getUserMedia', video.deviceId ?? null, video.width, video.height, video.frameRate.ideal ?? video.frameRate)

      const fail = (name) => Object.assign(new Error(name), { name })
      if (!plugged.length) throw fail('NotFoundError')
      if (busy) throw fail('NotReadableError')

      return (plugged.find(({ id }) => id === video.deviceId) ?? plugged[0]).id
    },
  }

  const listen = (name) => (fn) => (listeners[name] = fn)

  window.MiniVideoMe = {
    config,
    openPreferencesFile: () => note('openPreferencesFile'),
    toggleWindowSize: () => note('toggleWindowSize'),
    // The main process ignores an empty id, so only real ones count as sent.
    sendActiveVideoInputId: (id) => id && note('sendActiveVideoInputId', id),
    sendVideoInputDeviceList: (devices) => note('sendVideoInputDeviceList', devices.map(({ id }) => id)),
    whenVideoInputChanges: listen('videoInput'),
    whenRequestVideoInputList: listen('requestList'),
    whenLanguageUpdates: listen('language'),
    whenThemeUpdates: listen('theme'),
  }

  // What the original asks for, word for word: jsdom trims characters that browsers keep.
  const variables = new Map()
  document.documentElement.style.setProperty = (name, value) => variables.set(name, String(value ?? ''))

  const snapshot = () => {
    const status = document.querySelector('.message-wrapper h3')
    const video = document.querySelector('video')

    note('screen', {
      status: status?.textContent ?? null,
      video: video && { transform: video.style.transform, stream: video.srcObject ?? null },
      isFramed: document.querySelector('#wrapper')?.className === 'has-border has-clip-path',
      vars: ['--border-color', '--border-width', '--text-color', '--clip-path'].map((name) => variables.get(name) ?? ''),
      cursor: document.body.style.cursor,
    })
  }

  const ignore = () => {}
  process.on('unhandledRejection', ignore)

  const consoleError = console.error
  console.error = ignore

  try {
    evaluate('renderer', {
      window,
      document,
      self: window,
      location: window.location,
      navigator: { mediaDevices, userAgent: 'parity' },
      process: { platform: isMac ? 'darwin' : 'win32', env: {} },
      MessageChannel: undefined,
      setTimeout: clock.setTimeout,
      clearTimeout: clock.clearTimeout,
      setInterval: clock.setInterval,
      clearInterval: clock.clearInterval,
    })
    await clock.advance(0)
    snapshot()

    while (!input.done()) {
      const op = input.next(14)
      note('op', op)

      if (op < 3) {
        await clock.advance([1000, 3000, 250][op])
      } else if (op === 3) {
        plugged = DEVICES.slice(0, Math.min(DEVICES.length, plugged.length + 1))
        mediaDevices.ondevicechange?.()
      } else if (op === 4) {
        plugged = plugged.slice(1)
        mediaDevices.ondevicechange?.()
      } else if (op === 5) {
        busy = !busy
      } else if (op < 9) {
        window.dispatchEvent(new window.KeyboardEvent('keydown', KEYS[input.next(KEYS.length)]))
      } else if (op === 9) {
        window.dispatchEvent(new window.MouseEvent(input.next(2) ? 'mousemove' : 'dblclick'))
      } else if (op === 10) {
        listeners.theme?.(THEMES[input.next(THEMES.length)])
      } else if (op === 11) {
        listeners.language?.(LANGUAGES[input.next(LANGUAGES.length)])
      } else if (op === 12) {
        listeners.videoInput?.(DEVICES[input.next(DEVICES.length)].id)
      } else {
        listeners.requestList?.()
      }

      await clock.advance(0)
      snapshot()
    }

    return log
  } finally {
    console.error = consoleError
    process.off('unhandledRejection', ignore)
    window.close()
  }
}
