# The build plugins

Each one is a thin wrapper around the same `weft` binary, so a component compiles identically in
Xcode, Android Studio, VS Code and CI. None of them ships inside an application: a plugin runs at
build time and writes source files, and the application depends on nothing from Weft.

| Plugin | What it does | Where it goes |
| --- | --- | --- |
| `swiftpm` | A build-tool plugin that runs `weft build` before the Swift compiler | `Package.swift` |
| `gradle` | A task that runs `weft build`, wired before `compileKotlin` | `build.gradle.kts` |
| `vite` | A plugin that regenerates on change and triggers hot reload | `vite.config.ts` |

## The binary each one uses

In order: the `WEFT` environment variable, a project-local `.local/weft/current/bin/weft`, then
`weft` on `PATH`. A team that pins the release in `weft.lock` gets the same bytes everywhere;
one that does not gets whatever is installed, and `weft doctor` says so.
