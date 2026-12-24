// Every workflow in .github parses and says what it needs to: a runner and at least one step.
// A workflow that cannot be read is one that never runs, and nothing else here would notice.
import { readdirSync, readFileSync } from 'node:fs'

const directory = '.github/workflows'
const files = readdirSync(directory).filter(
  (name) => name.endsWith('.yml') || name.endsWith('.yaml'),
)
if (files.length === 0) {
  console.error('workflow-check: no workflows found')
  process.exit(1)
}

let failed = false
for (const file of files.sort()) {
  let parsed: { jobs?: Record<string, { 'runs-on'?: unknown; steps?: unknown }> } | undefined
  try {
    parsed = Bun.YAML.parse(readFileSync(`${directory}/${file}`, 'utf8')) as typeof parsed
  } catch (error) {
    failed = true
    console.error(`${file}: ${error instanceof Error ? error.message : error}`)
    continue
  }
  const jobs = parsed?.jobs ?? {}
  if (Object.keys(jobs).length === 0) {
    failed = true
    console.error(`${file}: no jobs`)
    continue
  }
  for (const [name, job] of Object.entries(jobs)) {
    if (!job['runs-on']) {
      failed = true
      console.error(`${file}: job ${name} names no runner`)
    }
    if (!Array.isArray(job.steps) || job.steps.length === 0) {
      failed = true
      console.error(`${file}: job ${name} has no steps`)
    }
  }
}

if (failed) process.exit(1)
console.log(`workflow-check: ${files.length} workflows parse`)
