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

| Crate | Job |
| --- | --- |
| `weft-diag` | Spans, the error-code registry, and the renderer every surface reports through |
| `weft-config` | `weft.config`, `weft.lock`, toolchain profiles and the compatibility policy |

More crates land with the IR, the readers, the passes and the emitters. Each one does a single
job, and a reader never knows about an emitter: they meet at the IR.

## Rules the layout enforces

**Zero runtime.** Nothing in this repository ships inside an application. The emitters write
source code and stop.

**One contract.** The IR is the only thing readers, passes, emitters and tools agree on. Its
schema is versioned, and every release ships migrations forward, so old components keep
compiling.

**Nothing is privileged.** All three readers support the same subset and produce identical IR. A
component written in Swift, Kotlin or Vue generates the same output on every platform, and the
conformance suite proves it.

**Profiles, not guesses.** An emitter never uses an API newer than the team's declared minimum
operating system without an availability check, and never writes syntax the declared language
version cannot compile.

## Diagnostics

Every rule Weft enforces is one row in `crates/weft-diag/src/code.rs`, carrying the long form
`weft explain` prints. Adding a rule means adding a row, which keeps the table in
[diagnostics.md](diagnostics.md) and the editor message in step automatically.
