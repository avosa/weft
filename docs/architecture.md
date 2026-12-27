# Architecture

One Rust core. Every surface a developer touches is a thin wrapper around it, so a component
compiles identically in Xcode, Android Studio, VS Code, CI and the browser playground.

```
surfaces      SwiftPM plugin   Gradle plugin   Vite plugin   weft CLI   language server
                        \            |             |            /            /
inputs        components (.ui.vue / .ui.swift / .ui.kt), weft.config, weft.lock,
              design tokens (DTCG 2025.10), adapters
                                       |
readers       Vue reader        SwiftUI reader        Compose reader
                                       |
IR                        Weft IR: versioned schema, with migrations
                                       |
passes               check  ->  resolve  ->  target profile
                                       |
emitters      SwiftUI emitter   Compose emitter   Vue emitter
                                       |
outputs       Swift package     Gradle module     Vue components
                                       |
verification  reader conformance, golden files per emitter, snapshots at every width class
```

## Crates

Crates are named for what they do, with no prefix: the repository is already called Weft.

| Crate | Job |
| --- | --- |
| `diag` | Spans, the error-code registry, and the renderer every surface reports through |
| `config` | `weft.config`, `weft.lock`, toolchain profiles and the compatibility policy |
| `ir` | The view tree, the type system, the expression grammar, width classes and themes |
| `tokens` | DTCG 2025.10 tokens, resolved per width class and per appearance |
| `read-vue` | The Vue subset reader |
| `read-tree` | What the tree-sitter readers share: nodes, scopes and grammar diagnostics |
| `read-swift` | The `SwiftUI` subset reader |
| `read-compose` | The Compose subset reader |
| `pass` | Check, resolve, and the adapters they read |
| `plugin` | The reader and emitter traits, and the registry a build consults |
| `emit` | What every emitter shares: the writer, the header, the token names |
| `emit-swiftui` | `SwiftUI` views, against the declared iOS minimum |
| `emit-compose` | Composable functions, against the declared SDK level |
| `emit-vue` | Vue single-file components, with nothing framework-specific in them |
| `cli` | The `weft` binary, and the registry this build carries |
| `wasm` | The same core as `WebAssembly`, behind four functions, for the playground |
| `author` | Writing a component back out as source a person edits, in any of the three |
| `registry` | The readers and emitters a build carries, which every surface asks for |
| `conformance` | The proof that all three readers produce identical IR for one component |

Each crate does a single job, and a reader never knows about an emitter: they meet at the IR.

## Width classes

One set of five on all three platforms, measured in density-independent units, with no gap
between them.

| Class | Width | Preview at |
| --- | --- | --- |
| `compact` | under 600 | 390 |
| `medium` | 600 to 839 | 744 |
| `expanded` | 840 to 1199 | 1024 |
| `large` | 1200 to 1599 | 1366 |
| `xlarge` | 1600 and up | 1920 |

A class describes the space available, never the device, so split screen, multi-window and a
resized browser tab all change class while the app runs. Values are mobile-first: a class a value
is not written for inherits the next smaller one, and a value written only for a wide class still
draws on a phone rather than vanishing.

## Tokens

A token holds a value per width class **and** per appearance. The base file is the light
appearance at every width; each further layer overrides it for one appearance or one class, so a
palette never drifts between light and dark.

```toml
[design]
reference = "ios"
tokens = "weft/tokens.json"

[[design.layers]]
file = "weft/tokens.dark.json"
theme = "dark"

[[design.layers]]
file = "weft/tokens.expanded.json"
width = "expanded"
```

A colour that is the same in light and dark is reported, because it almost always means the dark
layer was forgotten. `examples/tokens` is a working set.

## Targets and languages are open

A target is a short identifier: `ios`, `android`, `web`, and anything else a team needs, such as
`harmonyos`, `macos`, `linux` or `web-react`. What an identifier means is carried by the emitter
registered for it, not by a list in the core, so a new platform or a second framework on an
existing one is a crate that implements one trait.

The same is true of authoring languages. Weft ships the Vue reader and names the two that come
next; a reader for React, Svelte or anything else registers itself the same way.

```
weft targets        # what this build reads and writes
```

Three things make this real rather than a promise:

- **The IR is the contract**, and it is published, versioned and JSON-serialisable. An emitter
  outside Rust reads the document `weft build --ir` writes and owes Weft nothing.
- **Nothing is privileged.** Weft's own three targets use only the public surface: the IR, the
  token set, the adapters, the width classes, the diagnostics.
- **Adapters are keyed by identifier.** Every key in an adapter that is not `kind` or `doc` names
  a target, and a framework falls back to its platform's symbol, so `web-react` uses the `web`
  component until a project names one for it.

[extending.md](extending.md) has the two traits and a worked example.

## Rules the layout enforces

**Zero runtime.** Nothing in this repository ships inside an application. The emitters write
source code and stop.

**One contract.** The IR is the only thing readers, passes, emitters and tools agree on. Its
schema is versioned, and every release ships migrations forward, so old components keep
compiling.

**Nothing is privileged.** All three readers support the same subset and produce identical IR. A
component written in Swift, Kotlin or Vue generates the same output on every platform, and the
conformance suite proves it.

**One arrangement, one definition — found by shape, not by name.** A name check catches one name
meaning two things. The other direction is the dangerous one: two names meaning one thing, which no
name can reveal because the names differing is the whole of the problem. Weft compares the shape of
what each component draws — which primitives, nested how — and says so when two match.

**A shape is arrangement.** A panel rounded where it meets the room and square where it meets the
screen is a shape, not a material, so Weft says it: `radius-top` and `radius-bottom` reach SwiftUI's
uneven rectangle, Compose's named corners and the CSS shorthand. What the panel is made of — its
glass, its blur, the way it is dragged away — stays the platform's.

**One line, one screen.** A property Weft carries has to mean the same thing on all three
platforms, or it is refused rather than written. `disabled` is said on the element that answers a
tap, because that is the one place all three agree: SwiftUI would otherwise pass it down to every
child, Compose has nothing to put it on, and the browser ignores it outside a form control. Where
three platforms would disagree, Weft says no and names the thing to write instead.

**Profiles, not guesses.** An emitter never uses an API newer than the team's declared minimum
operating system without an availability check, and never writes syntax the declared language
version cannot compile.

## Surfaces

| Surface | What it is |
| --- | --- |
| `weft` | The command line: init, check, build, dev, audit, import, eject, transfer, fmt |
| `playground` | The core as `WebAssembly`; it reads the Vue subset, the command line reads all three |
| `weft lsp` | One language server for Xcode, Android Studio, VS Code and `WebStorm` |
| `plugins/swiftpm` | A build-tool plugin that runs the binary before the Swift compiler |
| `plugins/gradle` | A cacheable task that runs it before anything compiles Kotlin |
| `plugins/vite` | A plugin that regenerates on change and reloads the browser |
| `playground` | The core as `WebAssembly`, showing a component beside its three outputs |
| `snapshots/` | What the output renders to at every width class, pinned and checked by the gate |
| `tools/weft-sync` | Installs the release a project pins, on a machine with no Rust |

Every one of them wraps the same core, so a component compiles identically wherever it is read.

## Unsafe

There is no unsafe block anywhere in Weft. One crate allows the lint, because exporting a symbol
across the `WebAssembly` ABI needs an attribute the lint covers; `tools/unsafe-check.sh` proves
both halves of that claim on every gate.

## Diagnostics

Every rule Weft enforces is one row in `crates/diag/src/code.rs`, carrying the long form
`weft explain` prints. Adding a rule means adding a row, which keeps the table in
[diagnostics.md](diagnostics.md) and the editor message in step automatically.

## The toolchain

The Rust version is pinned in `.rust-version` and nowhere else. `rust-toolchain.toml` points
rustup at it, `nix/rust.nix` fetches that exact release by the digest the channel publishes, and
`tools/toolchain-sync` installs the same bytes under `.local/rust` on a machine with no Nix. The
gate compares `cargo --version` against the pin and refuses to run against anything else, so a
lint never passes on one machine and fails on another.

Teams using Weft install none of this: they get a prebuilt binary, pinned by `weft.lock`.
