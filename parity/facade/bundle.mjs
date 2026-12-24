// Bundles the untouched original sources into three CommonJS files the simulators evaluate.
import { build } from 'esbuild'
import { existsSync, readFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const parity = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const original = join(parity, 'original')

if (!existsSync(join(original, 'src/main/index.ts'))) {
  throw new Error('parity/original is empty: run `git submodule update --init`')
}

// The menu shows the version in package.json. The port has its own, so the original gets that one:
// it is the only thing about it that changes.
const [, version] = readFileSync(join(parity, '../Cargo.toml'), 'utf8').match(/^version = "(.*)"/m)
const portVersion = {
  name: 'port-version',
  setup({ onLoad }) {
    onLoad({ filter: /package\.json$/ }, ({ path }) => {
      if (path !== join(original, 'package.json')) return
      const contents = JSON.stringify({ ...JSON.parse(readFileSync(path, 'utf8')), version })
      return { contents, loader: 'json' }
    })
  },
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
  plugins: [portVersion],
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
