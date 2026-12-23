// Downloads the Weft binary a project pins into .local/weft, so a web team needs no Rust.
//
// The version comes from weft.lock and nowhere else. A digest pinned there is what the archive is
// checked against, and the digest published beside the archive is the fallback. A mismatch stops
// the install rather than putting an unverified binary on the machine.
import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { accessSync, chmodSync, constants, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, unlinkSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

/** Where to install from and to. */
export interface InstallOptions {
  /** The directory holding weft.config and weft.lock. */
  root: string
  /** Where the release lives, for a mirror or for a test. */
  releaseBase?: string
  /** Where to say what happened. */
  log?: (message: string) => void
}

/** The host triple a release is published for. */
export function hostTriple(): string {
  const architectures: Record<string, string> = { arm64: 'aarch64', x64: 'x86_64' }
  const architecture = architectures[process.arch]
  if (!architecture) throw new Error(`Weft: unsupported architecture ${process.arch}`)
  const vendors: Record<string, string> = {
    darwin: 'apple-darwin',
    linux: 'unknown-linux-gnu',
    win32: 'pc-windows-msvc',
  }
  const vendor = vendors[process.platform]
  if (!vendor) throw new Error(`Weft: unsupported host ${process.platform}`)
  return `${architecture}-${vendor}`
}

/** The version weft.lock pins, and any digest it pins for this host. */
export function readLock(root: string): { version: string; digest?: string } {
  let text: string
  try {
    text = readFileSync(join(root, 'weft.lock'), 'utf8')
  } catch {
    throw new Error(`Weft: no weft.lock in ${root}. Run \`weft upgrade --write\` to pin a release.`)
  }
  const version = /^weft\s*=\s*"([^"]+)"/m.exec(text)?.[1]
  if (!version) throw new Error('Weft: weft.lock names no version. Run `weft upgrade --write`.')
  const triple = hostTriple().replaceAll('.', '\\.')
  const digest = new RegExp(`^${triple}\\s*=\\s*"([0-9a-f]+)"`, 'm').exec(text)?.[1]
  return { version, digest }
}

/** Install the pinned binary, and return where it landed. */
export async function install(options: InstallOptions): Promise<string> {
  const log = options.log ?? ((message: string) => console.log(message))
  const { version, digest } = readLock(options.root)
  const binary = process.platform === 'win32' ? 'weft.exe' : 'weft'
  const home = join(options.root, '.local/weft', version)
  const destination = join(home, 'bin', binary)

  try {
    accessSync(destination, constants.X_OK)
    link(join(options.root, '.local/weft/current'), home, binary)
    log(`Weft ${version} is already installed at ${join(home, 'bin')}`)
    return destination
  } catch {
    // Not installed yet, which is the whole point of this function.
  }

  const triple = hostTriple()
  const extension = process.platform === 'win32' ? 'zip' : 'tar.gz'
  const name = `weft-${version}-${triple}.${extension}`
  const base =
    options.releaseBase || `https://github.com/avosa/weft/releases/download/v${version}`

  log(`Weft: fetching ${name}`)
  const archive = await read(`${base}/${name}`)
  if (!archive) throw new Error(`Weft: no release of weft ${version} for ${triple} at ${base}`)

  const published = digest ? undefined : await read(`${base}/${name}.sha256`)
  const expected =
    digest ?? new TextDecoder().decode(published ?? new Uint8Array()).trim().split(' ')[0]
  if (!expected) {
    throw new Error(`Weft: no digest published for ${name}; refusing to install unverified`)
  }
  const actual = createHash('sha256').update(archive).digest('hex')
  if (expected !== actual) {
    throw new Error(
      `Weft: digest mismatch for ${name}\n  expected ${expected}\n  found    ${actual}`,
    )
  }

  // tar reads both formats on every host this supports, including Windows 10 and later, so the
  // archive is unpacked by the system rather than by a parser written here.
  const work = mkdtempSync(join(tmpdir(), 'weft-install-'))
  try {
    const archivePath = join(work, name)
    writeFileSync(archivePath, archive)
    const result = spawnSync('tar', ['-xf', archivePath, '-C', work], { stdio: 'ignore' })
    if (result.status !== 0) throw new Error(`Weft: ${name} could not be unpacked`)
    mkdirSync(join(home, 'bin'), { recursive: true })
    const unpacked = join(work, 'bin', binary)
    writeFileSync(destination, readFileSync(unpacked))
    chmodSync(destination, 0o755)
  } finally {
    rmSync(work, { recursive: true, force: true })
  }

  link(join(options.root, '.local/weft/current'), home, binary)
  log(`Weft ${version} installed at ${join(home, 'bin')}`)
  return destination
}

/** The whole file, or nothing when there is none. */
async function read(url: string): Promise<Uint8Array | undefined> {
  if (url.startsWith('file://') || url.startsWith('/')) {
    try {
      return readFileSync(url.replace(/^file:\/\//, ''))
    } catch {
      return undefined
    }
  }
  const response = await fetch(url)
  if (!response.ok) return undefined
  return new Uint8Array(await response.arrayBuffer())
}

/** Point "current" at the version just installed, copying it where a link is not allowed. */
function link(current: string, target: string, binary: string): void {
  try {
    unlinkSync(current)
  } catch {
    // Nothing to replace.
  }
  try {
    symlinkSync(target, current, 'junction')
  } catch {
    mkdirSync(join(current, 'bin'), { recursive: true })
    writeFileSync(join(current, 'bin', binary), readFileSync(join(target, 'bin', binary)))
    chmodSync(join(current, 'bin', binary), 0o755)
  }
}
