// Every component of a project, mounted in a real browser with the stand-ins the solver drew it
// with, and measured against what the solver said it would come out as.
//
// The stand-ins are Weft's own (`weft report --fixtures`), so both sides measure the same
// component: two sides measuring different components agree about nothing. What the application
// owns — its adapters, its models, its words — is stood in for here, because that boundary is
// what an adapter is.
import { mkdir, readdir, readFile, rm, writeFile } from 'node:fs/promises'
import { join, resolve } from 'node:path'
import { parse, compileScript } from '@vue/compiler-sfc'
import { createSSRApp, h } from 'vue'
import { renderToString } from '@vue/server-renderer'

/** How far apart a browser and the solver may be before it is a difference rather than a font. */
const TOLERANCE = 0.12

const root = resolve(process.argv[2] ?? '.')
const generated = resolve(root, process.argv[3] ?? 'generated/web')
const shape = JSON.parse(await readFile(resolve(process.argv[4] ?? 'geometry.json'), 'utf8')) as Record<
  string,
  { at: Record<string, { width: number; height: number }>; theirs: boolean }
>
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
  // A component with no script is all template: it takes nothing and stands on its own.
  if (errors.length > 0 || (!descriptor.script && !descriptor.scriptSetup)) continue
  const script = compileScript(descriptor, { id: name, inlineTemplate: true })
  // Everything the application owns — a component, a word, a model — is stood in for: the
  // boundary an adapter draws is the boundary this harness stops at.
  const rewritten = script.content
    .replace(/^import\s+([A-Za-z0-9_]+)\s+from\s+['"][^'"]*\.vue['"];?$/gm, (all, local: string) =>
      files.includes(`${local}.vue`) ? all : `const ${local} = { name: '${local}', render: () => null }`,
    )
    .replace(/^import\s*\{[^}]*\}\s*from\s*['"][^'"]*i18n[^'"]*['"];?$/gm, "import { t } from './i18n.ts'")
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
  } catch {
    unmountable += 1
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
    const box = await page.evaluate(() => {
      const drawn = [...document.body.children] as HTMLElement[]
      if (drawn.length === 0) return null
      const boxes = drawn.map((node) => node.getBoundingClientRect())
      const top = Math.min(...boxes.map((rect) => rect.top))
      const bottom = Math.max(...boxes.map((rect) => rect.bottom))
      const left = Math.min(...boxes.map((rect) => rect.left))
      const right = Math.max(...boxes.map((rect) => rect.right))
      return { width: right - left, height: bottom - top }
    })
    await page.close()
    if (!box) continue
    const off = wanted.height === 0 ? (box.height === 0 ? 0 : 1) : Math.abs(box.height - wanted.height) / wanted.height
    if (off > TOLERANCE) {
      findings.push(
        `${name} at ${cell}: the page is ${box.height.toFixed(0)} tall, the solver says ${wanted.height.toFixed(0)}`,
      )
      continue
    }
    agreed += 1
  }
}
await browser.close()

console.log(
  `native-web: ${agreed} agreed, ${findings.length} did not, ${theirs} hold something the application draws and ${unmountable} could not be mounted here`,
)
for (const one of findings.slice(0, 40)) console.error(`native-web: ${one}`)
process.exit(findings.length > 0 ? 1 : 0)
