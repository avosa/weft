# Contributing

## Getting the toolchain

One command, on a machine with no Rust at all:

```sh
sh tools/toolchain-sync
```

It fetches the pinned Rust, checks it against the digest the release channel publishes before
unpacking a byte, installs it under `.local/rust`, and points git at `.githooks`. With Nix
instead, `sh nix/ensure.sh develop` gives you the same toolchain in a shell, and installs Nix
first if the machine has none.

## Before you push

```sh
sh tools/gate.sh
```

The gate is formatting, the lint wall, the whole test suite and a release build, then the output
itself: the generated Swift, Kotlin and Vue compiled by their own tooling, the build plugins run,
and every component rendered at all five width classes against the snapshots in `snapshots/`. It
is the same thing CI runs, and nothing lands red.

On a Mac it checks two things CI cannot: that the generated SwiftUI type-checks, and that the
SwiftPM plugin runs. Hosted macOS runners are not available to this project, so a change to the
Swift emitter is proven by running the gate on a Mac before it is pushed.

A change that is meant to change what Weft writes updates the snapshots in the same commit:
`sh tools/snapshot-web.sh --bless`, then read the diff before you keep it.

## How the code is laid out

One crate per job, under `crates/`. A reader never knows about an emitter; both meet at the IR.
`docs/architecture.md` has the whole map.

## Rules that keep the output honest

- **One shared primitive, never a copy.** A behaviour that two crates need belongs to the crate
  below both of them.
- **Every diagnostic teaches.** A new rule adds a row to the registry, with a long form that
  names the allowed alternative, and a test that renders it.
- **Both themes, every width.** A change to an emitter is proven at every width class, in light
  and dark, on every platform it touches.
- **The subset is the contract.** Anything a reader accepts, all three emitters can write.
