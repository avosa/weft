# Installing Weft

## Today: from source

**Weft has no release yet.** Nothing is published: there is no archive to download, no npm package
and no version for `weft.lock` to pin, so every installer below reports that it has nothing to
fetch. Until the first version is cut, build the compiler:

```sh
git clone https://github.com/avosa/weft && cd weft
cargo build --release          # target/release/weft
```

Then point your project at it. Each build plugin takes the path, and all three read the `WEFT`
variable first:

```sh
WEFT=/path/to/weft/target/release/weft
```

```kotlin
// build.gradle.kts
weft { binary.set("/path/to/weft/target/release/weft") }
```

```ts
// vite.config.ts
weft({ binary: '/path/to/weft/target/release/weft' })
```

The rest of this page is how installing works once there is a version to install, which is when
the first application using Weft ships.

## A team that writes components

You need the binary and nothing else. No Rust, no Nix, no checkout of Weft.

```sh
sh tools/weft-sync          # the version weft.lock names
sh tools/weft-sync 0.3.1    # a version, before a lock exists
```

It installs into `.local/weft/<version>/bin/weft` and points `.local/weft/current` at it. That is
exactly where all three build plugins look, so nothing else has to be configured, and nothing is
installed outside the project.

Each ecosystem has the same thing in its own idiom:

| You build with | The command |
| --- | --- |
| Vite, Nuxt, anything on npm | `npx weft-sync` (or `bunx`), shipped with `@weft/vite` |
| Gradle | `./gradlew weftInstall` |
| `SwiftPM` or Xcode | `swift package plugin weft-install` |

The Vite plugin installs on its own when there is nothing to run, because a web build already
reaches the network and a person waiting on a dev server should not have to read an error first.
Gradle and `SwiftPM` do not: a Gradle build is often offline by policy, and a `SwiftPM` prebuild
plugin runs in a sandbox with no network at all, which is correct. Those two ask you to run one
command, once.

## Verification

Every archive has its digest published beside it, and every installer checks it. A mismatch stops
the install; nothing unverified is ever written.

A team that wants to pin the bytes rather than trust the release writes the digests down:

```toml
# weft.lock
weft = "0.3.1"

[binaries]
aarch64-apple-darwin = "8f0cc50f…"
x86_64-unknown-linux-gnu = "1b9e44a2…"
```

A digest pinned there wins over the one published beside the archive, and `weft upgrade --write`
keeps it: Weft never writes these itself, because a release cannot know its own digest.

`weft doctor` says which release the project pins and whether the binary you are running is that
one, which is the difference that otherwise shows up later as an unexplained diff.

## Someone working on Weft itself

```sh
sh tools/toolchain-sync     # the pinned Rust, into .local/rust, and the repo hooks
cargo build --release
```

or, with Nix:

```sh
sh nix/ensure.sh develop
```

`.rust-version` is the single pin, and the gate fails closed when the toolchain on `PATH` is not
the one it names. `docs/toolchain.md` has the detail.

## What a release holds

One archive per host, each with a `.sha256` beside it, a `SHA256SUMS` covering all of them, and
the installer script itself, so a project with no checkout of Weft can still fetch it:

```
weft-0.3.1-aarch64-apple-darwin.tar.gz
weft-0.3.1-aarch64-apple-darwin.tar.gz.sha256
weft-0.3.1-aarch64-unknown-linux-gnu.tar.gz
weft-0.3.1-x86_64-apple-darwin.tar.gz
weft-0.3.1-x86_64-pc-windows-msvc.zip
weft-0.3.1-x86_64-unknown-linux-gnu.tar.gz
SHA256SUMS
weft-sync
```

`.github/workflows/release.yml` builds them, with the same toolchain pin a laptop installs, on a
tag beginning with `v`.
