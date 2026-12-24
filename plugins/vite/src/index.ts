// The Vite plugin. It runs the weft binary when a shared component changes, so the generated Vue
// is always what the sources describe, and the browser reloads the moment it lands. Nothing from
// Weft ends up in the bundle: the plugin writes Vue at build time, and Vue is all Vite sees.
import { spawnSync } from 'node:child_process'
import { accessSync, constants, existsSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import type { Plugin, ViteDevServer } from 'vite'

export interface WeftOptions {
  /** The directory holding weft.config. Found by walking up when it is not given. */
  root?: string
  /** The binary to run. The WEFT variable, then the project-local toolchain, then PATH. */
  binary?: string
  /** Whether to generate on every build, not only in development. */
  build?: boolean
  /** Whether to install the pinned binary when there is none to run. On by default. */
  install?: boolean
  /** Where releases live, for a mirror. The published releases by default. */
  releaseBase?: string
}

/** The directory holding weft.config, searching `start` and every parent. */
export function findRoot(start: string): string {
  let directory = resolve(start)
  for (;;) {
    if (existsSync(join(directory, 'weft.config'))) return directory
    const parent = dirname(directory)
    if (parent === directory) {
      throw new Error(
        `Weft: no weft.config in ${start} or any parent directory. ` +
          'Run `weft init` at the root of your repository.',
      )
    }
    directory = parent
  }
}

/** The binary to run: the WEFT variable, the project-local toolchain, then PATH. */
export function findBinary(root: string): string {
  const named = process.env.WEFT
  if (named) return named
  const local = join(root, '.local/weft/current/bin/weft')
  try {
    accessSync(local, constants.X_OK)
    return local
  } catch {
    return 'weft'
  }
}

/** Whether a binary of that name can actually be run. */
export function canRun(binary: string): boolean {
  return spawnSync(binary, ['--version'], { stdio: 'ignore' }).status === 0
}

/** Whether a changed file is one Weft reads. */
export function isWeftSource(file: string): boolean {
  return /\.ui\.(vue|swift|kt)$/.test(file) || /weft(\.config|\/.*\.(json|toml))$/.test(file)
}

/** Generates Vue from the shared components, and reloads the browser when it changes. */
export default function weft(options: WeftOptions = {}): Plugin {
  let root = ''
  let binary = ''
  let server: ViteDevServer | undefined

  const generate = (): boolean => {
    const result = spawnSync(binary, ['--root', root, 'build'], {
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'pipe'],
    })
    if (result.status === 0) return true
    // The diagnostics Weft prints are the ones the terminal and the editors show, so they are
    // passed through rather than summarised.
    const message = `${result.stderr ?? ''}${result.stdout ?? ''}`.trim()
    server?.config.logger.error(message || 'Weft: the build failed', { timestamp: true })
    return false
  }

  return {
    name: 'weft',

    async configResolved(config) {
      root = options.root ? resolve(options.root) : findRoot(config.root)
      binary = options.binary ?? findBinary(root)
      // A machine with no Weft on it installs the one the lock pins, rather than failing with a
      // command the person would have had to look up.
      if (options.install !== false && !canRun(binary)) {
        const { install } = await import('./install.ts')
        binary = await install({
          root,
          releaseBase: options.releaseBase,
          log: (message) => config.logger.info(message),
        })
      }
    },

    buildStart() {
      if (options.build === false) return
      generate()
    },

    configureServer(created) {
      server = created
      // The sources live outside the Vite root, so the watcher is told about them.
      created.watcher.add(join(root, 'weft'))
      created.watcher.add(join(root, 'weft.config'))
      created.watcher.on('all', (_event, file) => {
        if (!isWeftSource(file)) return
        if (generate()) {
          created.config.logger.info('weft: regenerated', { timestamp: true })
        }
      })
    },
  }
}
