// Renders every generated component at all five width classes and compares the result with the
// snapshot beside it. A width class is a decision Weft makes about layout, so this is the check
// that the decision actually reaches the page rather than only the source.
//
// `--bless` rewrites the snapshots. Read the diff before you do.
import { mkdir, readdir, readFile, rm, writeFile } from 'node:fs/promises'
import { join, resolve } from 'node:path'
import { parse, compileScript } from '@vue/compiler-sfc'
import { createSSRApp } from 'vue'
import { renderToString } from '@vue/server-renderer'

import { components, props as fixtures } from './fixtures'

const classes = ['compact', 'medium', 'expanded', 'large', 'xlarge'] as const
const root = resolve(import.meta.dir, '../..')
const generated = join(root, 'examples/chat/web/app/components/weft')
const snapshots = join(root, 'snapshots/web')
const work = resolve(import.meta.dir, '.work')
const bless = process.argv.includes('--bless')

const files = (await readdir(generated)).filter((name) => name.endsWith('.vue')).sort()
if (files.length === 0) {
  console.error('snapshot-web: no generated components found')
  process.exit(1)
}

await rm(work, { recursive: true, force: true })
await mkdir(work, { recursive: true })
await mkdir(snapshots, { recursive: true })

// The width a component reads comes from a generated module; a fixed one makes a render a test.
// The window and the parent are the same width here, which is what a full-width render means.
await writeFile(
  join(work, 'weft-width.ts'),
  `import { ref } from 'vue'
export const weftWidthClasses = ${JSON.stringify(classes)} as const
export type WeftWidthClass = (typeof weftWidthClasses)[number]
export let weftFixedWidth: WeftWidthClass = 'compact'
export function weftSetWidth(width: WeftWidthClass) { weftFixedWidth = width }
export function useWeftWidth() { return ref(weftFixedWidth) }
export function useWeftWindowWidth() { return ref(weftFixedWidth) }
export function weftPick<T>(values: Partial<Record<WeftWidthClass, T>>, width: WeftWidthClass) {
  const index = weftWidthClasses.indexOf(width)
  for (let i = index; i >= 0; i -= 1) {
    const value = values[weftWidthClasses[i]]
    if (value !== undefined) return value
  }
  for (const candidate of weftWidthClasses) {
    const value = values[candidate]
    if (value !== undefined) return value
  }
  return undefined
}
`,
)

// The app's own translation helper, which the generated Vue imports from where weft.config says.
await writeFile(
  join(work, 'i18n.ts'),
  `export function t(key: string, holes?: Record<string, unknown>) {
  return holes ? \`\${key} \${JSON.stringify(holes)}\` : key
}
`,
)

const transpiler = new Bun.Transpiler({ loader: 'ts' })
let failed = 0
let written = 0

// Every component is compiled before any is rendered, because one may import another.
const modules = new Map<string, string>()
for (const file of files) {
  const name = file.replace(/\.vue$/, '')
  const source = await readFile(join(generated, file), 'utf8')
  const { descriptor, errors } = parse(source, { filename: file })
  if (errors.length > 0) {
    for (const error of errors) console.error(`${file}: ${error.message}`)
    failed += 1
    continue
  }

  const script = compileScript(descriptor, { id: name, inlineTemplate: true })
  // The app's own components are stood in for by the fixtures and registered globally, so their
  // imports are dropped before this is compiled.
  // The app's own components are stood in for by the fixtures: each import is pointed at a
  // module beside the compiled component that hands back the stand-in.
  const script_source = script.content.replace(
    /^(import\s+(\w+)\s+from\s+)['"][^'"]*\/ui\/(\w+)\.vue['"]/gm,
    (_all, head: string, _local: string, component: string) => `${head}'./ui-${component}.ts'`,
  )
  for (const component of script_source.matchAll(/'\.\/ui-(\w+)\.ts'/g)) {
    await writeFile(
      join(work, `ui-${component[1]}.ts`),
      `import { components } from '../fixtures'\nexport default components.${component[1]}\n`,
    )
  }
  const module = join(work, `${name}.js`)
  // A sibling is imported as a single-file component; here it is the module beside it.
  const compiled = transpiler
    .transformSync(script_source)
    // The transpiler normalises the quotes, so both spellings are rewritten.
    .replaceAll(/from ["']\.\/([A-Za-z0-9_]+)\.vue["']/g, 'from "./$1.js"')
    // The app's modules resolve to the stand-ins beside the compiled components.
    .replaceAll(/from ["']@chat\/i18n["']/g, 'from "./i18n.ts"')

  await writeFile(module, compiled)
  modules.set(name, module)
}

for (const [name, module] of modules) {
  for (const width of classes) {
    const { weftSetWidth } = await import(join(work, 'weft-width.ts'))
    weftSetWidth(width)
    // Each width needs its own module instance, because the width is read once at setup.
    const loaded = await import(`${module}?width=${width}`)
    const app = createSSRApp(loaded.default, fixtures[name] ?? {})
    for (const [componentName, component] of Object.entries(components)) {
      app.component(componentName, component)
    }

    let html: string
    try {
      html = await renderToString(app)
    } catch (error) {
      console.error(`${name} at ${width}: ${error instanceof Error ? error.message : error}`)
      failed += 1
      continue
    }

    const pretty = `${html.replaceAll('><', '>\n<')}\n`
    const path = join(snapshots, `${name}.${width}.html`)
    const before = await readFile(path, 'utf8').catch(() => undefined)
    if (before === pretty) continue
    if (bless) {
      await writeFile(path, pretty)
      written += 1
      continue
    }
    failed += 1
    console.error(`snapshot-web: ${name} at ${width} is not what the snapshot holds`)
    if (before === undefined) {
      console.error(`  no snapshot yet; run with --bless to write one`)
    } else {
      console.error(difference(before, pretty))
    }
  }
}

if (failed > 0) process.exit(1)
if (bless) {
  console.log(`snapshot-web: wrote ${written} snapshots`)
} else {
  console.log(`snapshot-web: ${files.length * classes.length} renders match their snapshots`)
}

/** The first line that differs, with the lines around it. */
function difference(before: string, after: string): string {
  const left = before.split('\n')
  const right = after.split('\n')
  for (let i = 0; i < Math.max(left.length, right.length); i += 1) {
    if (left[i] === right[i]) continue
    const from = Math.max(0, i - 2)
    const context = left.slice(from, i).map((line) => `  ${line}`)
    return [
      ...context,
      `  snapshot ${left[i] ?? '(nothing)'}`,
      `  rendered ${right[i] ?? '(nothing)'}`,
    ].join('\n')
  }
  return '  the files differ only in length'
}
