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

Each plugin can put that binary there, in its own idiom: `npx weft-sync` from the Vite package,
`./gradlew weftInstall`, and `swift package plugin weft-install`. The Vite plugin does it on its
own when there is nothing to run, because a web build already reaches the network; the other two
ask, because a Gradle build is often offline by policy and a `SwiftPM` prebuild plugin has no
network at all. [docs/install.md](../docs/install.md) has the whole picture.

## What proves each one

`tools/verify-plugins.sh` compiles all three and then runs them: the `SwiftPM` plugin through a
consumer package whose only source Weft writes, the Gradle task against a project it generates
Kotlin into, and a real Vite build that leaves the generated Vue behind. A second Gradle run has
to report nothing to do, because the task declares its inputs and its output and Gradle caches on
them. The Vite dev server's watcher is driven too, by `tools/vite-watch.ts`: a source is changed
and the generated file has to change with it.
