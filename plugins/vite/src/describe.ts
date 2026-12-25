// The one build description, as the compiler writes it.
//
// Everything a build tool needs to know about a project comes from `weft project describe --json`
// and from nowhere else. A plugin that parses weft.config itself, or that knows which extensions
// Weft reads, or that guesses where a target writes, is a second copy of the compiler's own
// knowledge — and it goes wrong the first time the compiler learns something new.
import { spawnSync } from 'node:child_process'
import { isAbsolute, join } from 'node:path'

/** One layer of design tokens. */
export interface TokenLayer {
  path: string
  theme: string
  width: string | null
}

/** One component source. */
export interface SourceFile {
  path: string
  language: string
}

/** One generated file, and who owns it. */
export interface OutputFile {
  path: string
  component: string | null
  ownership: 'managed' | 'detached'
}

/** One target: where it writes and what it writes there. */
export interface TargetFacts {
  id: string
  writes: string
  extension: string
  out: string
  outputs: OutputFile[]
}

/** Everything a build tool needs to know about one project. */
export interface Description {
  weft: string
  ir: number
  root: string
  project: { name: string; language: string }
  inputs: {
    config: string
    lock: string | null
    components: string[]
    adapters: string
    tokens: TokenLayer[]
    sources: SourceFile[]
  }
  components: { name: string; source: string; language: string; uses: string[]; adapters: string[]; slots: string[] }[]
  targets: TargetFacts[]
  ownership: { manifest: string; managed: number; detached: number }
  plugins: { reads: string[]; writes: string[] }
}

/** Ask the compiler to describe the project. Throws with its own diagnostics where it cannot. */
export function describe(binary: string, root: string): Description {
  const result = spawnSync(binary, ['--root', root, 'project', 'describe', '--json'], {
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'pipe'],
  })
  if (result.status !== 0) {
    const said = `${result.stderr ?? ''}${result.stdout ?? ''}`.trim()
    throw new Error(said || `Weft: \`${binary} project describe\` failed`)
  }
  return JSON.parse(result.stdout) as Description
}

/** A path from the description, resolved against the project root. */
export function at(description: Description, path: string): string {
  return isAbsolute(path) ? path : join(description.root, path)
}

/** Every file a change is a reason to compile again: the sources, the tokens, the configuration. */
export function watched(description: Description): string[] {
  const { inputs } = description
  const paths = [
    inputs.config,
    ...(inputs.lock ? [inputs.lock] : []),
    inputs.adapters,
    ...inputs.components,
    ...inputs.tokens.map((layer) => layer.path),
    ...inputs.sources.map((source) => source.path),
  ]
  return [...new Set(paths.map((path) => at(description, path)))]
}
