// What rust-anything records. Every function runs the original sources from `parity/original`;
// the structured inputs are strings on purpose, so any generated string is a valid scenario.
// @ts-ignore: plain JavaScript modules
import { runMain } from './main-sim.mjs'
// @ts-ignore: plain JavaScript modules
import { runRenderer } from './renderer-sim.mjs'
// @ts-ignore: plain JavaScript modules
import { evaluate } from './shared.mjs'

const helpers = (isMac: boolean): any =>
  evaluate('helpers', { process: { platform: isMac ? 'darwin' : 'win32', env: {} } })

/** `src/shared/helpers/keyboard/normalize.ts` */
export function normalizeShortcutKey(key: string, isMac: boolean): string {
  return helpers(isMac).normalizeShortcutKey(key)
}

/** `src/shared/helpers/converters.ts` */
export function hexToDecimal(hex: string): number {
  return helpers(true).hexToDecimal(hex)
}

/** The bytes of `config.json` after a launch that found `config` in it. */
export async function configAfterLaunch(config: string, isMac: boolean): Promise<string> {
  return (await runMain(config, isMac, '')).file
}

/** Everything the main process does during a scenario, in order. */
export async function mainProcess(config: string, isMac: boolean, ops: string): Promise<unknown> {
  return (await runMain(config, isMac, ops)).log
}

/** Everything the renderer does and shows during a scenario, in order. */
export async function renderer(config: string, isMac: boolean, ops: string): Promise<unknown> {
  const launched = (await runMain(config, isMac, '')).file
  return runRenderer(JSON.parse(launched), isMac, ops)
}
