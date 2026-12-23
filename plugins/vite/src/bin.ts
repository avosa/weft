#!/usr/bin/env node
// `weft-sync`: install the Weft binary this project pins. The same thing tools/weft-sync does in
// a checkout, for a project that installs the plugin from a registry instead.
import { findRoot } from './index'
import { install } from './install'

const base = process.env.WEFT_RELEASE_BASE
const start = process.argv[2] ?? process.cwd()

try {
  await install({ root: findRoot(start), releaseBase: base })
} catch (error) {
  console.error(error instanceof Error ? error.message : String(error))
  process.exit(1)
}
