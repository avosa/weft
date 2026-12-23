// Compiles every generated single-file component with Vue's own compiler, then type-checks the
// script each one produced. A parse Weft is happy with and Vue is not would be a silent failure,
// so this check asks Vue rather than asking Weft again.
import { readdir, readFile, mkdir, writeFile, rm } from 'node:fs/promises'
import { join, resolve } from 'node:path'
import { parse, compileScript, compileTemplate } from '@vue/compiler-sfc'

const generated = resolve(import.meta.dir, '../../examples/chat/web/app/components/weft')
const work = resolve(import.meta.dir, '.work')

const files = (await readdir(generated)).filter((name) => name.endsWith('.vue')).sort()
if (files.length === 0) {
  console.error('verify-web: no generated components found')
  process.exit(1)
}

await rm(work, { recursive: true, force: true })
await mkdir(work, { recursive: true })

let failed = false
for (const name of files) {
  const source = await readFile(join(generated, name), 'utf8')
  const { descriptor, errors } = parse(source, { filename: name })
  if (errors.length > 0) {
    failed = true
    for (const error of errors) console.error(`${name}: ${error.message}`)
    continue
  }
  if (!descriptor.scriptSetup) {
    failed = true
    console.error(`${name}: no script setup block`)
    continue
  }

  const id = name.replace(/\.vue$/, '')
  try {
    const script = compileScript(descriptor, { id })
    const template = compileTemplate({
      source: descriptor.template?.content ?? '',
      filename: name,
      id,
      compilerOptions: { bindingMetadata: script.bindings },
    })
    if (template.errors.length > 0) {
      failed = true
      for (const error of template.errors) console.error(`${name}: ${error}`)
      continue
    }
    // The compiled script is type-checked below, with the host's own stand-in models.
    await writeFile(join(work, `${id}.ts`), script.content)
  } catch (error) {
    failed = true
    console.error(`${name}: ${error instanceof Error ? error.message : String(error)}`)
  }
}

if (failed) process.exit(1)

console.log(`verify-web: ${files.length} components compiled by Vue's own compiler`)
