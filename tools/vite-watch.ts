// Starts a Vite dev server with the Weft plugin, changes a component, and waits for the generated
// Vue to change with it. The build path is covered by verify-plugins.sh; this is the watcher,
// which is the half a person actually works against.
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { createServer } from 'vite'

const root = process.argv[2]
if (!root) {
  console.error('vite-watch: give the project directory')
  process.exit(1)
}

const generated = join(root, 'web/src/weft/generated/Greeting.vue')
const source = join(root, 'weft/components/Greeting.ui.vue')

const weft = (await import(join(process.argv[3] ?? '.', 'plugins/vite/src/index.ts'))).default
const server = await createServer({
  root,
  logLevel: 'silent',
  configFile: false,
  plugins: [weft({ root })],
  server: { middlewareMode: true },
})

// The plugin generates on configResolved, so the first write is already on disk.
const before = readFileSync(generated, 'utf8')

writeFileSync(source, readFileSync(source, 'utf8').replace('Hello, {{ name }}', 'Hi, {{ name }}'))

const deadline = Date.now() + 15_000
let after = before
while (Date.now() < deadline) {
  await new Promise((wake) => setTimeout(wake, 200))
  after = readFileSync(generated, 'utf8')
  if (after !== before) break
}

await server.close()

if (after === before) {
  console.error('vite-watch: the dev server did not regenerate when the source changed')
  process.exit(1)
}
if (!after.includes('Hi, ')) {
  console.error('vite-watch: it regenerated, but not from the changed source')
  process.exit(1)
}
console.log('vite-watch: the dev server regenerated when the source changed')
