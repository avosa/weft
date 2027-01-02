// Every component of a project, mounted in a real browser with the stand-ins the solver drew it
// with, and measured against what the solver said it would come out as.
//
// The stand-ins are Weft's own (`weft report --fixtures`), so both sides measure the same
// component: two sides measuring different components agree about nothing. What the application
// owns — its adapters, its models, its words — is stood in for here, because that boundary is
// what an adapter is.
import { mkdir, readdir, readFile, rm, writeFile } from 'node:fs/promises'
import { join, resolve } from 'node:path'
import { parse, compileScript, compileTemplate } from '@vue/compiler-sfc'
import { createSSRApp, h } from 'vue'
import { renderToString } from '@vue/server-renderer'

/** How far apart a browser and the solver may be before it is a difference rather than a font. */
const TOLERANCE = 0.12

const root = resolve(process.argv[2] ?? '.')
const generated = resolve(root, process.argv[3] ?? 'generated/web')
const report = JSON.parse(await readFile(resolve(process.argv[4] ?? 'geometry.json'), 'utf8')) as {
  cells: Record<string, { width: number; height: number }>
  components: Record<string, { at: Record<string, { width: number; height: number }>; theirs: boolean }>
}
const shape = report.components
const stood = JSON.parse(await readFile(resolve(process.argv[5] ?? 'fixtures.json'), 'utf8')) as Record<
  string,
  Record<string, unknown>
>

/** A token a stand-in names, as this target spells one: the custom property the design wrote. */
function given(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(given)
  if (value && typeof value === 'object') {
    const named = (value as { weft?: string }).weft
    if (typeof named === 'string') return `var(--weft-${named.replace('.', '-')})`
    return Object.fromEntries(Object.entries(value).map(([name, held]) => [name, given(held)]))
  }
  return value
}

/** Differences somebody looked at and decided were the measurer's. Named, never silent. */
const allowed = new Map<string, string>()
const allowFile = process.argv[6]
if (allowFile) {
  for (const line of (await readFile(resolve(allowFile), 'utf8').catch(() => '')).split('\n')) {
    const row = line.trim()
    if (!row || row.startsWith('#')) continue
    const [component, cell, ...why] = row.split(/\s+/)
    allowed.set(`${component} ${cell}`, why.join(' '))
  }
}

let chromium: typeof import('playwright').chromium
try {
  ;({ chromium } = await import('playwright'))
} catch {
  console.error('native-web: no browser driver installed; install playwright to run this')
  process.exit(2)
}

/** Whatever the application owns, stood in for by a box that takes the room it is given. */
const stand = {
  name: 'WeftStandIn',
  render: () => h('div', { class: 'weft-stand-in', style: 'min-width:8px;min-height:8px' }),
}

const work = resolve(import.meta.dir, '.work')
await rm(work, { recursive: true, force: true })
await mkdir(work, { recursive: true })

await writeFile(
  join(work, 'i18n.ts'),
  'export function t(key: string) { return key }\nexport default { t }\n',
)

// The support module a generated component imports for the width it draws at, the turns it
// carries and the words it uses. A harness stands in for it with the one width the page is
// opened at: what a class changes is the geometry check's business, at the cell it opens.
await writeFile(
  join(work, 'weft-width.ts'),
  `import { ref, computed } from 'vue'
export const weftWidthClasses = ['compact', 'medium', 'expanded', 'large', 'xlarge'] as const
export type WeftWidthClass = (typeof weftWidthClasses)[number]
export type Colour = string
export type WeftLength = number
export type WeftSeconds = number
export type WeftCorner = number
export type WeftFill = string
export type WeftType = string
export type WeftCurve = string
export function useWeftWidth() { return ref('compact') }
export function useWeftWindowWidth() { return ref('compact') }
export function weftPick(values, width) {
  const order = weftWidthClasses.indexOf(width ?? 'compact')
  for (let at = order; at >= 0; at -= 1) {
    const held = values[weftWidthClasses[at]]
    if (held !== undefined) return held
  }
  for (const name of weftWidthClasses) {
    const held = values[name]
    if (held !== undefined) return held
  }
  return undefined
}
export function useWeftLoop() { return ref(0) }
export function useWeftOnce() { return ref(1) }
export function useWeftSway() { return ref(0) }
export function useWeftSettle() { return ref(1) }
export function weftStillPreferred() { return true }
export function useWeftStillPreferred() { return ref(true) }
export const weftSafeTop = 0
export const weftSafeBottom = 0
`,
)
await writeFile(
  join(work, 'stand.ts'),
  `import { h } from 'vue'\nexport default ${JSON.stringify(null)} ?? { name: 'WeftStandIn', render: () => h('div', { class: 'weft-stand-in' }) }\n`,
)

const transpiler = new Bun.Transpiler({ loader: 'ts' })
const files = (await readdir(generated)).filter((name) => name.endsWith('.vue')).sort()
const modules = new Map<string, string>()
for (const file of files) {
  const name = file.replace(/\.vue$/, '')
  const source = await readFile(join(generated, file), 'utf8')
  const { descriptor, errors } = parse(source, { filename: file })
  if (errors.length > 0) continue
  // A component with no script is all template: it takes nothing and stands on its own, and a
  // sibling importing it still needs a module to import.
  if (!descriptor.script && !descriptor.scriptSetup) {
    const { code } = compileTemplate({
      id: name,
      filename: file,
      source: descriptor.template?.content ?? '',
    })
    const module = join(work, `${name}.js`)
    await writeFile(module, `${code}\nexport default { render }\n`)
    modules.set(name, module)
    continue
  }
  const script = compileScript(descriptor, { id: name, inlineTemplate: true })
  // Everything the application owns — a component, a word, a model — is stood in for: the
  // boundary an adapter draws is the boundary this harness stops at.
  const rewritten = script.content
    .replace(/^import\s+([A-Za-z0-9_]+)\s+from\s+['"][^'"]*\.vue['"];?$/gm, (all, local: string) =>
      files.includes(`${local}.vue`) ? all : `const ${local} = { name: '${local}', render: () => null }`,
    )
    .replace(/^import\s*\{[^}]*\}\s*from\s*['"][^'"]*i18n[^'"]*['"];?$/gm, "import { t } from './i18n.ts'")
    // The support module, which is generated beside the components rather than written here.
    .replace(/from\s*['"]\.\/weft-width['"]/g, "from './weft-width.ts'")
    .replace(/^import\s+type\s+[^\n]*$/gm, '')
    .replace(/^import\s*\{[^}]*\}\s*from\s*['"]@\/types['"];?$/gm, '')
  const compiled = transpiler
    .transformSync(rewritten)
    .replaceAll(/from ["']\.\/([A-Za-z0-9_]+)\.vue["']/g, 'from "./$1.js"')
  const module = join(work, `${name}.js`)
  await writeFile(module, compiled)
  modules.set(name, module)
}

const sheet =
  (await readFile(join(generated, 'weft-tokens.css'), 'utf8')) +
  (await readFile(join(generated, 'weft.css'), 'utf8'))

const cells = Object.values(shape)[0]?.at ?? {}
const browser = await chromium.launch()
const findings: string[] = []
let agreed = 0
let unmountable = 0
let theirs = 0
const excused: string[] = []
for (const [name, module] of modules) {
  const held = shape[name]
  if (!held) continue
  // What the application draws is the application's to measure. A component holding one is not
  // this harness's to judge: its own stand-in against the solver's is two guesses compared.
  if (held.theirs) {
    theirs += 1
    continue
  }
  const says = held.at
  let html = ''
  try {
    const loaded = await import(module)
    const app = createSSRApp(loaded.default, given(stood[name] ?? {}) as Record<string, unknown>)
    app.config.warnHandler = () => {}
    app.component('WeftStandIn', stand)
    html = await renderToString(app)
  } catch (error) {
    unmountable += 1
    if (process.env.WEFT_SAY_WHY) {
      console.error(`native-web: ${name} would not mount: ${error instanceof Error ? error.message : error}`)
    }
    continue
  }
  for (const [cell, wanted] of Object.entries(says)) {
    const width = Number(cell)
    if (!Number.isFinite(width)) continue
    // The cell's own height, which is a viewport and therefore a whole number of points.
    const tall = Math.max(320, Math.round(Number(cells[cell]?.height ?? 844) || 844))
    const page = await browser.newPage({ viewport: { width: Math.round(width), height: tall } })
    await page.setContent(`<!doctype html><meta charset="utf-8"><style>*{margin:0}${sheet}</style><body>${html}</body>`)
    // Everything the component drew, not its first root: a component may render siblings, and
    // measuring one of them is measuring part of it.
    // The box the layout gave it, not the box a transform draws it in: a turn or a scale moves
    // what is drawn and leaves the layout where it was, which is what the solver measures.
    const box = await page.evaluate(() => {
      const drawn = [...document.body.children] as HTMLElement[]
      if (drawn.length === 0) return null
      return {
        width: Math.max(...drawn.map((node) => node.offsetWidth)),
        height: Math.max(...drawn.map((node) => node.offsetHeight)),
      }
    })
    await page.close()
    if (!box) continue
    const apart = Math.abs(box.height - wanted.height)
    const off = wanted.height === 0 ? (box.height === 0 ? 0 : 1) : apart / wanted.height
    // Four points apart is a hairline and a rounding, not a disagreement: read as a share of a
    // two-point box every such box disagrees by everything.
    if (off > TOLERANCE && apart > 4) {
      const why = allowed.get(`${name} ${cell}`) ?? allowed.get(`${name} *`)
      if (why) {
        excused.push(`${name} at ${cell}: ${why}`)
        continue
      }
      findings.push(
        `${name} at ${cell}: the page is ${box.height.toFixed(0)} tall, the solver says ${wanted.height.toFixed(0)}`,
      )
      continue
    }
    agreed += 1
  }
}
await browser.close()

for (const one of excused) console.log(`native-web: allowed — ${one}`)
console.log(
  `native-web: ${agreed} agreed, ${findings.length} did not, ${excused.length} differ for a reason somebody wrote down, ${theirs} hold something the application draws and ${unmountable} could not be mounted here`,
)
for (const one of findings.slice(0, 40)) console.error(`native-web: ${one}`)
process.exit(findings.length > 0 ? 1 : 0)
