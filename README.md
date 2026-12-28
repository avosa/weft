<div align="center">

# Weft

**One component, three native apps. Weft compiles a component written in Vue, SwiftUI or
Compose into ordinary SwiftUI, Jetpack Compose and Vue 3 source code, ahead of time, with no
runtime, bridge or JavaScript engine inside your apps.**

[![license](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE.md)
[![platforms](https://img.shields.io/badge/platforms-iOS%20%7C%20Android%20%7C%20Web-informational.svg)](#what-you-get)

[What you get](#what-you-get) &nbsp;&middot;&nbsp;
[How it works](#how-it-works) &nbsp;&middot;&nbsp;
[Authoring](#authoring) &nbsp;&middot;&nbsp;
[Documentation](docs/) &nbsp;&middot;&nbsp;
[Contributing](CONTRIBUTING.md)

</div>

## What you get

Three native apps that share one design and one component, and still feel like themselves.
Nothing extra ships: the output is plain Swift, Kotlin and TypeScript that your existing build
compiles, debugs and profiles like any other screen.

| | |
| --- | --- |
| In your app | Nothing. No engine, no interpreter, no JavaScript runtime, no custom element set |
| Native look | Real `SwiftUI`, Compose and HTML components, or your own, through adapters |
| Authoring | Vue 3, `SwiftUI` or Compose, whichever a developer already knows |
| Shared exactly | Layout, spacing, radii, colours, type scale, content, brand components |
| Native on purpose | System fonts, toggles, pickers, sheets, back gestures, ripples, text scaling |
| Adaptive | Five width classes from phone to desktop monitor, enforced by the compiler |
| Leaving | `weft eject` turns any generated file into ordinary hand-written code |
| Extending | A target or a language is an identifier plus one trait, not a change to the core |

## How it works

Three readers turn each authoring language into one typed, versioned intermediate
representation. Three emitters turn that into idiomatic source for each platform, generated
against the exact toolchain versions your project declares.

```
Vue, SwiftUI or Compose  ->  Weft IR  ->  SwiftUI views, Compose functions, Vue components
```

One Rust core powers every surface, so a component compiles identically in Xcode, Android
Studio, VS Code, CI and the browser playground. See [docs/architecture.md](docs/architecture.md).

Targets are open identifiers. Weft ships `ios`, `android` and `web`; `harmonyos`, `macos`,
`linux`, `web-react` and anything else is an emitter that registers itself, against the same
published IR. [docs/extending.md](docs/extending.md) is the guide.

## Authoring

Each component has exactly one source file, in one language. The other two are generated,
marked read-only, and overwritten on every build. Weft never syncs an edit from a generated file
back to the source.

`weft import` turns a component an application already has into a Weft source, in its own
language or another one. `weft transfer` changes which language owns a component: it writes the
new source, removes the old one, and refuses anything that would not survive the move.

## Errors that teach

Every diagnostic names the line, explains the rule in plain English and suggests the fix.

```sh
weft explain E0200
```

## Day one

```sh
weft integrate --plan   # every change it would make to this repository, making none of them
weft integrate          # find the apps, write the config, register the build plugins, build once
```

That is the whole of it on an application that already exists. One command at a time, where you
would rather:

```sh
weft init     # look at the project, write one config file and a component to start from
              # `--language swift` or `--language compose` starts from a native component
weft check    # read every component and run every rule
weft build    # write the generated source
weft dev      # watch and regenerate
```

Or let each build do it: a `SwiftPM` build-tool plugin, a Gradle task and a Vite plugin all wrap
the same binary. See [plugins/](plugins/).

### One build description

Every one of those plugins asks the compiler what a project is, rather than working it out:

```sh
weft project describe --json
```

That is the only description — the files it reads, every component and what each leans on, every
target with every file it writes and who owns each, and what this build of the compiler can read
and write. A build tool that reads it needs nothing else, and one that knows anything else is one
that will be wrong the first time the compiler learns something new.

[docs/diagnostics.md](docs/diagnostics.md) lists every one.

## What it costs

Nothing on this page is a performance claim, because the numbers that would support one mostly do
not exist yet. [docs/laboratory.md](docs/laboratory.md) is the record: what has been measured, by
which tool and on what day, and — the longer half — every axis that has not been, with what each
one needs. A number that is not in that file is not said anywhere else.

## Install

**Weft has no release yet, so today you build it.** It needs Rust and nothing else:

```sh
git clone https://github.com/avosa/weft
cd weft
cargo install --path crates/cli      # puts `weft` in ~/.cargo/bin
weft --version
```

Then, in the repository your components will live in:

```sh
weft init          # writes weft.config, tokens and one component
weft build         # writes SwiftUI, Compose and Vue into each client
```

Each build plugin reads the `WEFT` variable, so an installed `weft` needs no further configuration.

The first version is cut once the first application has adopted Weft. From then on, using Weft needs
nothing but Weft: the compiler is one static binary, the code it writes is ordinary Swift, Kotlin and
TypeScript your own build compiles, and one command installs the release a project pins.
[docs/install.md](docs/install.md) has both paths, source first.

**Working on Weft** needs the toolchain, and one command installs it. Either way, you never
install Rust yourself.

```sh
sh tools/toolchain-sync     # the pinned Rust in .local/rust, plus the git hooks
sh tools/gate.sh            # formatting, lints, tests, the release build
```

Or, with Nix, one shell with everything in it:

```sh
sh nix/ensure.sh develop    # installs Nix itself if the machine has none
```

The version is pinned in `.rust-version` and nowhere else, and the installer covers macOS, Linux
with glibc or musl, Windows, FreeBSD and NetBSD, on every architecture the Rust channel
publishes. [docs/toolchain.md](docs/toolchain.md) has the table.

## The playground

The same compiler, in a browser, showing a component beside its three outputs.

```sh
sh tools/build-playground.sh
python3 -m http.server --directory playground 8080
```

## Licence

Apache 2.0. See [LICENSE.md](LICENSE.md) and [NOTICE.md](NOTICE.md).
