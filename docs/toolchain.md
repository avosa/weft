# The toolchain

**Using Weft needs nothing but Weft.** The compiler is one static binary, and the code it writes
is ordinary Swift, Kotlin and TypeScript that your own build compiles. No Rust, no Node, no JVM,
nothing extra inside your apps.

**Working on Weft** needs the toolchain, and one command installs it on a machine that has
neither Rust nor Nix.

## One pin, one place

`.rust-version` holds the version and nothing else does. `rust-toolchain.toml` points rustup at
it, `nix/rust.nix` fetches that exact release by the digest the channel publishes, and
`tools/toolchain-sync` installs the same bytes without Nix. `tools/gate.sh` compares
`cargo --version` against the pin and refuses to run against anything else, so a lint never
passes on one machine and fails on another.

## Without Nix

```sh
sh tools/toolchain-sync
```

It works out the host, confirms the channel publishes a toolchain for it before downloading a
byte, checks the archive against the digest the channel publishes, unpacks it under
`.local/rust/<version>`, points `current` at it, and sets `core.hooksPath` to `.githooks`.

| Host | Triple it installs |
| --- | --- |
| macOS, Apple silicon or Intel | `aarch64-apple-darwin`, `x86_64-apple-darwin` |
| Linux with glibc | `aarch64-unknown-linux-gnu`, `x86_64-unknown-linux-gnu`, `i686-…` |
| Linux with musl, such as Alpine | `aarch64-unknown-linux-musl`, `x86_64-unknown-linux-musl` |
| Linux on 32-bit ARM | `armv7-unknown-linux-gnueabihf` |
| Linux on RISC-V | `riscv64gc-unknown-linux-gnu` |
| Windows, in the shell git ships | `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc` |
| Windows with no Visual Studio runtime | falls back to `x86_64-pc-windows-gnu` |
| FreeBSD, NetBSD | `x86_64-unknown-freebsd`, `x86_64-unknown-netbsd` |

On Windows the installer uses a junction rather than a symlink, because a plain checkout has no
privilege to make one, and it falls back to piping `xz` where `tar` cannot read it directly.

## With Nix

```sh
sh nix/ensure.sh develop
```

`nix/ensure.sh` puts a Nix already on the machine back on this shell's `PATH`, installs one if
there is none, and turns flakes on once, so a `nix` command in this repository never answers
"command not found". The shell covers `aarch64-darwin`, `x86_64-darwin`, `aarch64-linux` and
`x86_64-linux`; Windows has no Nix, and `tools/toolchain-sync` serves it.

A system with no recorded digest fails the shell by name rather than fetching on trust.

## The gate

```sh
sh tools/gate.sh          # formatting, lints, tests, release build, shell scripts, docs table
sh tools/gate.sh --fast   # the same without the release build, which is what pre-commit runs
```

The hooks are `pre-commit` (the fast gate), `commit-msg` (the message check) and `pre-push` (the
whole gate). `tools/toolchain-sync` wires them; nothing lands red.
