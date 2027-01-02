// Whether a browser lays a component out where the solver said it would.
//
// The page is the component's own snapshot — the HTML the generated Vue renders — under the
// project's own stylesheet, opened at each cell. What the browser measures is held to what
// `weft report --geometry` says, within the tolerance a different text engine earns: a browser
// shapes words with its own fonts, and the solver says it approximates.
import { readdir, readFile } from 'node:fs/promises'
import { join, resolve } from 'node:path'

/** How far apart a browser and the solver may be before it is a difference rather than a font. */
const TOLERANCE = 0.12

/** The cells, by the width class each snapshot is named for. */
const CELLS: Record<string, { width: number; height: number }> = {
  compact: { width: 390, height: 844 },
  medium: { width: 744, height: 1133 },
  expanded: { width: 1024, height: 1366 },
  large: { width: 1366, height: 1024 },
}


const snapshots = resolve(process.argv[2] ?? 'snapshots/web')
const styles = resolve(process.argv[3] ?? 'baseline/generated/web/weft.css')
const tokens = resolve(process.argv[4] ?? 'baseline/generated/web/weft-tokens.css')
const said = JSON.parse(await readFile(resolve(process.argv[5] ?? 'geometry.json'), 'utf8')) as {
  cells: Record<string, { width: number; height: number }>
  components: Record<string, { at: Record<string, { width: number; height: number }>; theirs: boolean }>
}

/** Which cell of the project's own set a width class stands for, by the room it was given. */
const NAMED: Record<string, string> = {}
for (const [width, cell] of Object.entries(CELLS)) {
  const found = Object.entries(said.cells).find(([, room]) => room.width === cell.width)
  if (found) NAMED[width] = found[0]
}

/** Differences somebody looked at and decided were the measurer's. Named, never silent. */
const allowed = new Map<string, string>()
for (const line of (await readFile(resolve(import.meta.dir, 'allowed'), 'utf8').catch(() => '')).split('\n')) {
  const said = line.trim()
  if (!said || said.startsWith('#')) continue
  const [component, cell, ...why] = said.split(/\s+/)
  allowed.set(`${component} ${cell}`, why.join(' '))
}

let chromium: typeof import('playwright').chromium
try {
  ;({ chromium } = await import('playwright'))
} catch {
  console.error('native-web: no browser driver installed; install playwright to run this')
  process.exit(2)
}

const sheet = (await readFile(tokens, 'utf8')) + (await readFile(styles, 'utf8'))
const files = (await readdir(snapshots)).filter((name) => name.endsWith('.html')).sort()
if (files.length === 0) {
  console.error(`native-web: no snapshots under ${snapshots}`)
  process.exit(1)
}

const browser = await chromium.launch()
const findings: string[] = []
const excused: string[] = []
let held = 0
for (const file of files) {
  const [component, width] = file.replace(/\.html$/, '').split('.')
  const cell = CELLS[width]
  const wanted = said.components[component]?.at[NAMED[width] ?? '']
  if (!cell || !wanted) continue
  const body = await readFile(join(snapshots, file), 'utf8')
  const page = await browser.newPage({ viewport: cell })
  await page.setContent(
    `<!doctype html><meta charset="utf-8"><style>*{margin:0}${sheet}</style><body>${body}</body>`,
  )
  const box = await page.evaluate(() => {
    const first = document.body.firstElementChild as HTMLElement | null
    if (!first) return null
    const rect = first.getBoundingClientRect()
    return { width: rect.width, height: rect.height }
  })
  await page.close()
  if (!box) {
    findings.push(`${component} at ${width}: the page drew nothing`)
    continue
  }
  const off = (drawn: number, says: number) =>
    says === 0 ? (drawn === 0 ? 0 : 1) : Math.abs(drawn - says) / says
  const tall = off(box.height, wanted.height)
  if (tall > TOLERANCE) {
    const why = allowed.get(`${component} ${width}`)
    if (why) {
      excused.push(`${component} at ${width}: ${why}`)
      continue
    }
    findings.push(
      `${component} at ${width}: the page is ${box.height.toFixed(0)} tall, the solver says ${wanted.height.toFixed(0)}`,
    )
    continue
  }
  held += 1
}
await browser.close()

if (findings.length > 0) {
  for (const one of findings) console.error(`native-web: ${one}`)
  console.error(`native-web: ${findings.length} of ${findings.length + held} did not agree`)
  process.exit(1)
}
if (held === 0) {
  console.error('native-web: no component was measured; the snapshots and the report name different components')
  process.exit(1)
}
for (const one of excused) console.log(`native-web: allowed — ${one}`)
console.log(
  `native-web: a browser laid ${held} components out where the solver said it would, and ${excused.length} differ for a reason somebody wrote down`,
)
