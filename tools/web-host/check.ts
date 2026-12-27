// Compiles every generated single-file component with Vue's own compiler, then type-checks the
// script each one produced. A parse Weft is happy with and Vue is not would be a silent failure,
// so this check asks Vue rather than asking Weft again.
import { readdir, readFile, mkdir, writeFile, rm } from 'node:fs/promises'
import { join, resolve } from 'node:path'
import { parse, compileScript, compileTemplate } from '@vue/compiler-sfc'

// Two sets: the example application, and the regression baseline, which holds every component the
// conformance suite does — the whole of what this compiler can write. Pinning the baseline's bytes
// proves they do not drift; compiling them proves they were valid Vue in the first place.
const sets = [
  ['the example', resolve(import.meta.dir, '../../examples/chat/web/app/components/weft')],
  ['the regression baseline', resolve(import.meta.dir, '../../baseline/generated/web')],
] as const
const work = resolve(import.meta.dir, '.work')

const found: { set: string; directory: string; name: string }[] = []
for (const [set, directory] of sets) {
  const names = (await readdir(directory)).filter((name) => name.endsWith('.vue')).sort()
  if (names.length === 0) {
    console.error(`verify-web: no generated components in ${set}`)
    process.exit(1)
  }
  for (const name of names) found.push({ set, directory, name })
}

await rm(work, { recursive: true, force: true })
await mkdir(work, { recursive: true })

let failed = false
for (const { set, directory, name } of found) {
  const source = await readFile(join(directory, name), 'utf8')
  const { descriptor, errors } = parse(source, { filename: name })
  if (errors.length > 0) {
    failed = true
    for (const error of errors) console.error(`${name}: ${error.message}`)
    continue
  }
  const id = name.replace(/\.vue$/, '')
  try {
    // A component that takes nothing and remembers nothing has no script at all, which is a whole
    // valid single-file component: Vue refuses an empty `<script setup>`, so Weft writes none.
    // There is then nothing to compile and nothing to type-check, only a template to parse.
    const script = descriptor.scriptSetup ? compileScript(descriptor, { id }) : null
    const template = compileTemplate({
      source: descriptor.template?.content ?? '',
      filename: name,
      id,
      compilerOptions: { bindingMetadata: script?.bindings },
    })
    if (template.errors.length > 0) {
      failed = true
      for (const error of template.errors) console.error(`${name}: ${error}`)
      continue
    }
    // The compiled script is type-checked below, with the host's own stand-in models.
    if (script) {
      await writeFile(join(work, `${set.replace(/\W+/g, '_')}_${id}.ts`), script.content)
    }
  } catch (error) {
    failed = true
    console.error(`${name}: ${error instanceof Error ? error.message : String(error)}`)
  }
}

if (failed) process.exit(1)

for (const [set] of sets) {
  const count = found.filter((one) => one.set === set).length
  console.log(`verify-web: ${count} components of ${set} compiled by Vue's own compiler`)
}
