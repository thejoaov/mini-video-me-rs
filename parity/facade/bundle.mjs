// Bundles the untouched original sources into three CommonJS files the simulators evaluate.
import { build } from 'esbuild'
import { existsSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const parity = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const original = join(parity, 'original')

if (!existsSync(join(original, 'src/main/index.ts'))) {
  throw new Error('parity/original is empty: run `git submodule update --init`')
}

const shared = {
  absWorkingDir: original,
  bundle: true,
  format: 'cjs',
  platform: 'node',
  target: 'node20',
  jsx: 'automatic',
  nodePaths: [join(parity, 'node_modules')],
  tsconfig: join(original, 'tsconfig.json'),
  loader: { '.css': 'empty' },
  define: { 'process.env.NODE_ENV': '"production"' },
  logLevel: 'warning',
}

await Promise.all([
  build({
    ...shared,
    entryPoints: ['src/main/index.ts'],
    external: ['electron', 'chokidar', 'electron-devtools-installer'],
    outfile: join(parity, 'dist/main.cjs'),
  }),
  build({
    ...shared,
    platform: 'browser',
    entryPoints: ['src/renderer/index.tsx'],
    outfile: join(parity, 'dist/renderer.cjs'),
  }),
  build({
    ...shared,
    stdin: {
      contents: `export * from './src/shared/helpers'`,
      resolveDir: original,
      loader: 'ts',
    },
    outfile: join(parity, 'dist/helpers.cjs'),
  }),
])
