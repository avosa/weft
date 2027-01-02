// What a real browser makes of the tokens Weft wrote, read back from the page rather than from
// the stylesheet: a custom property is a promise, and this is the browser keeping it.
//
// The harness is opt-in. It needs a browser, which the ordinary build never downloads; where
// none is installed this says so and stops, because a check nobody ran is a check that failed.
import { readFile } from 'node:fs/promises'
import { join, resolve } from 'node:path'

type Expected = {
  colours: Record<string, { light: string; dark: string }>
  type: Record<string, { size: number; weight: number }>
}

const root = resolve(process.argv[2] ?? '.')
const generated = process.argv[3] ?? 'generated/web'
const says = resolve(process.argv[4] ?? join(root, 'expected.json'))
const expected: Expected = JSON.parse(await readFile(says, 'utf8'))

let chromium: typeof import('playwright').chromium
try {
  ;({ chromium } = await import('playwright'))
} catch {
  console.error('native-web: no browser driver installed; install playwright to run this')
  process.exit(2)
}

const css = await readFile(join(root, generated, 'weft-tokens.css'), 'utf8')

/** One page holding a swatch per colour and a line per text style, so one read answers for all. */
function page(): string {
  const swatches = Object.keys(expected.colours)
    .map((name) => `<i data-colour="${name}" style="color: var(--weft-color-${name})"></i>`)
    .join('')
  const lines = Object.keys(expected.type)
    .map((name) => `<p data-type="${name}" style="font: var(--weft-type-${name})">Weft</p>`)
    .join('')
  return `<!doctype html><meta charset="utf-8"><style>${css}</style><body>${swatches}${lines}</body>`
}

/** What the browser ended up with, by token name. */
async function read(dark: boolean) {
  const browser = await chromium.launch()
  // The phone's width, because what the design says here is what it says at the phone: a token
  // written again for a wider class is that class's business, and the geometry check is where a
  // class is held to its own values.
  const context = await browser.newContext({
    colorScheme: dark ? 'dark' : 'light',
    viewport: { width: 390, height: 844 },
  })
  const sheet = await context.newPage()
  await sheet.setContent(page())
  const got = await sheet.evaluate(() => {
    const colours: Record<string, string> = {}
    for (const node of document.querySelectorAll('[data-colour]')) {
      colours[(node as HTMLElement).dataset.colour!] = getComputedStyle(node).color
    }
    const type: Record<string, { size: string; weight: string }> = {}
    for (const node of document.querySelectorAll('[data-type]')) {
      const style = getComputedStyle(node)
      type[(node as HTMLElement).dataset.type!] = { size: style.fontSize, weight: style.fontWeight }
    }
    return { colours, type }
  })
  await browser.close()
  return got
}

/** A colour as the browser says it, in the hex the tokens are written in, alpha and all. */
function hex(said: string): string {
  const parts = said.match(/[\d.]+/g)
  if (!parts || parts.length < 3) return said
  const channel = (at: number) => Number(parts[at]).toString(16).padStart(2, '0')
  const solid = `#${channel(0)}${channel(1)}${channel(2)}`
  const alpha = parts.length > 3 ? Number(parts[3]) : 1
  if (alpha >= 1) return solid
  return solid + Math.round(alpha * 255).toString(16).padStart(2, '0')
}

const findings: string[] = []
for (const dark of [false, true]) {
  const got = await read(dark)
  const appearance = dark ? 'dark' : 'light'
  for (const [name, forms] of Object.entries(expected.colours)) {
    const wanted = (dark ? forms.dark : forms.light).toLowerCase()
    const found = hex(got.colours[name] ?? '')
    if (found !== wanted) {
      findings.push(`color.${name} in the ${appearance}: the page drew ${found}, the design says ${wanted}`)
    }
  }
  if (dark) continue
  for (const [name, style] of Object.entries(expected.type)) {
    const found = got.type[name]
    const size = Number.parseFloat(found?.size ?? '0')
    if (Math.abs(size - style.size) > 0.5) {
      findings.push(`type.${name}: the page set ${size}px, the design says ${style.size}px`)
    }
    if (Number(found?.weight ?? 0) !== style.weight) {
      findings.push(`type.${name}: the page weighed ${found?.weight}, the design says ${style.weight}`)
    }
  }
}

if (findings.length > 0) {
  for (const said of findings) console.error(`native-web: ${said}`)
  process.exit(1)
}
console.log(
  `native-web: a browser read back ${Object.keys(expected.colours).length} colours in both appearances and ${Object.keys(expected.type).length} text styles as the design wrote them`
)
