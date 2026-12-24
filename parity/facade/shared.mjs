// Pieces both simulators use: evaluating a bundle in a fresh environment, a virtual clock,
// and the decoder that turns any string into a list of operations.
import { readFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { compileFunction } from 'node:vm'

const dist = resolve(dirname(fileURLToPath(import.meta.url)), '../dist')
const sources = new Map()

/** Evaluates `dist/<name>.cjs` with `scope` shadowing the globals it would otherwise see. */
export function evaluate(name, scope) {
  if (!sources.has(name)) {
    sources.set(name, readFileSync(join(dist, `${name}.cjs`), 'utf8'))
  }

  const module = { exports: {}, parent: null }
  const env = { module, exports: module.exports, __filename: '/app/main.js', __dirname: '/app', ...scope }

  compileFunction(sources.get(name), Object.keys(env), { filename: `${name}.cjs` })(...Object.values(env))

  return module.exports
}

const flushMicrotasks = () => new Promise((done) => setImmediate(done))

/** setTimeout/setInterval that only move when told to. */
export function virtualClock() {
  let now = 0
  let nextId = 1
  const timers = new Map()

  const add = (fn, delay, every) => {
    const id = nextId++
    timers.set(id, { id, fn, at: now + Math.max(0, delay || 0), every })
    return id
  }

  const nextDue = (limit) =>
    [...timers.values()]
      .filter((timer) => timer.at <= limit)
      .sort((a, b) => a.at - b.at || a.id - b.id)[0]

  async function advance(ms) {
    const limit = now + ms
    await flushMicrotasks()

    for (let timer = nextDue(limit); timer; timer = nextDue(limit)) {
      now = timer.at
      if (timer.every === undefined) timers.delete(timer.id)
      else timer.at = now + timer.every
      timer.fn()
      await flushMicrotasks()
    }

    now = limit
  }

  return {
    advance,
    setTimeout: (fn, delay) => add(fn, delay),
    clearTimeout: (id) => void timers.delete(id),
    setInterval: (fn, delay) => add(fn, delay, delay),
    clearInterval: (id) => void timers.delete(id),
  }
}

/** Reads a string as UTF-16 units: every string is a valid scenario. Capped so runs stay short. */
export function reader(ops) {
  let at = 0
  const units = Math.min(ops.length, 64)

  return {
    done: () => at >= units,
    next: (n) => (at < units ? ops.charCodeAt(at++) % n : 0),
  }
}

export const DEVICES = [
  { id: 'cam-a', label: 'FaceTime HD Camera' },
  { id: 'cam-b', label: 'OBS Virtual Camera' },
  { id: 'cam-c', label: 'Câmera do iPhone' },
]
