// The Vite plugin. It runs the weft binary when a shared component changes, so the generated Vue
// is always what the sources describe, and the browser reloads the moment it lands. Nothing from
// Weft ends up in the bundle: the plugin writes Vue at build time, and Vue is all Vite sees.
import { spawnSync } from 'node:child_process'
import { accessSync, constants, existsSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import type { Plugin, ViteDevServer } from 'vite'

import { type Description, describe, watched } from './describe.ts'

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

/**
 * Whether a changed file looks like one Weft reads, by its name alone.
 *
 * Superseded by `reads`, which asks the compiler instead of guessing. Kept because it was
 * exported: a plugin somebody wrote against it keeps working.
 */
export function isWeftSource(file: string): boolean {
  return /\.ui\.(vue|swift|kt)$/.test(file) || /weft(\.config|\/.*\.(json|toml))$/.test(file)
}

/**
 * Whether a changed file is one Weft reads.
 *
 * The description is the authority: it lists every source, every token layer and the
 * configuration, so nothing here needs to know which extensions the compiler claims. A file that
 * is new since the last description — a component somebody just added — is not in it yet, so a
 * file inside a directory the project reads from counts too.
 */
export function reads(description: Description, file: string): boolean {
  if (watched(description).includes(file)) return true
  const directories = [description.inputs.adapters, ...description.inputs.components]
  return directories.some((directory) => file.startsWith(join(description.root, directory)))
}

/** Generates Vue from the shared components, and reloads the browser when it changes. */
export default function weft(options: WeftOptions = {}): Plugin {
  let root = ''
  let binary = ''
  let description: Description | undefined
  let server: ViteDevServer | undefined

  const generate = (): boolean => {
    const result = spawnSync(binary, ['--root', root, 'build'], {
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'pipe'],
    })
    if (result.status === 0) {
      // A build can add or remove a component, which changes what there is to watch.
      try {
        description = describe(binary, root)
      } catch {
        // A project that will not describe itself still built; the old description stands.
      }
      return true
    }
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
      // One question to the compiler, answered once: what this project reads, what it writes, and
      // where. Nothing below works any of that out for itself.
      try {
        description = describe(binary, root)
        root = description.root
      } catch (error) {
        config.logger.warn(`weft: ${(error as Error).message}`, { timestamp: true })
      }
    },

    buildStart() {
      if (options.build === false) return
      generate()
    },

    configureServer(created) {
      server = created
      // The sources live outside the Vite root, so the watcher is told about them — by name,
      // from the description, rather than by guessing at a directory layout.
      for (const path of description ? watched(description) : [join(root, 'weft'), join(root, 'weft.config')]) {
        created.watcher.add(path)
      }
      created.watcher.on('all', (_event, file) => {
        if (description && !reads(description, file)) return
        if (generate()) {
          created.config.logger.info('weft: regenerated', { timestamp: true })
        }
      })
    },
  }
}
