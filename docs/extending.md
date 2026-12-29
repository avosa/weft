# Extending Weft

Weft ships three targets and three readers. Nothing in the compiler assumes that is all there will
ever be: the intermediate representation is the contract, and a target or a language is an open
identifier with a registered implementation behind it.

## The two ways in

| You want | You write | You do not touch |
| --- | --- | --- |
| A new platform to generate for (`harmonyos`, `macos`, `linux`, `windows`) | An emitter | Readers, the IR, the passes |
| A new framework on a platform Weft already covers (`web-react`, `web-svelte`) | An emitter | Readers, the IR, the passes |
| A new language to author in (React, Svelte, anything) | A reader | Emitters, the IR, the passes |

A reader turns source into IR. An emitter turns IR into source. Neither knows the other exists.

## Adding a target

```rust
use plugin::{Emitter, Generated, Target};

pub struct ArkUi;

impl Emitter for ArkUi {
    fn target(&self) -> Target {
        "harmonyos".parse().expect("a valid identifier")
    }

    fn extension(&self) -> &str {
        "ets"
    }

    fn min_touch_target(&self) -> f32 {
        48.0
    }

    fn emit(&self, context: &Context<'_>) -> Result<Vec<Generated>, Vec<Diagnostic>> {
        // Walk context.component.body and write ArkTS.
    }
}
```

Register it, name it in `weft.config`, and it generates alongside the three Weft ships:

```toml
[project]
targets = ["ios", "android", "web", "harmonyos"]

[output]
harmonyos = "harmony/entry/src/main/ets/weft"
```

An adapter then names what each component becomes there, beside the ones it already names:

```toml
[Avatar]
kind = "brand"
ios = "AppAvatar"
android = "AppAvatar"
web = "AppAvatar"
harmonyos = "AppAvatar"
```

Any key in an adapter that is not `kind` or `doc` is a target identifier, so a new target needs
no change to Weft to be adapted for.

## What an adapter takes

An adapter is written by hand on each target, so Weft cannot read its signature. `takes` says it
instead, and a component handing it anything else is a diagnostic rather than code the platform's
own compiler refuses later:

```toml
[Icon]
kind = "brand"
takes = ["name", "tint", "size: length = 13"]
```

An entry is a name, optionally what it carries and what it falls back to.

| Carries | What each target is handed |
| --- | --- |
| `length` | A measurement, written in the target's own unit: `13` on SwiftUI, `13.dp` on Compose, `13` as CSS pixels on the web. |
| `count` | A whole number of things, never a measurement. |
| *(nothing)* | Taken at its word and checked by the target's own compiler, which is where every adapter started. |

A default is the part that keeps the three honest. Without one, an argument a component leaves out
is whatever each hand-written adapter happened to start at — one glyph came out ten points on one
client, twenty density-independent pixels on the next and twenty-two CSS pixels on the third, and
nothing in the source said otherwise. A default is written into the call on every target, so the
source is what decides and the platform never is.

## Adding a language

```rust
impl Reader for Jsx {
    fn language(&self) -> Language {
        "react".parse().expect("a valid identifier")
    }

    fn extensions(&self) -> &[&str] {
        &["ui.tsx", "ui.jsx"]
    }

    fn read(&self, path: &Path, text: &str, report: &mut Report) -> Option<Component> {
        // Produce the same IR the Vue reader produces for the same component.
    }
}
```

The conformance suite is what keeps a new reader honest: the same component, written in every
language, has to produce byte-identical IR. A reader that passes it is interchangeable with the
others by construction. Add a directory under `conformance/` holding the same component in every
language, including yours, and `cargo test -p conformance` compares them; a difference is printed
as the first line that differs with the lines around it.

For a reader built on tree-sitter, start from `read-tree`: it wraps a node with the lookups a
reader actually needs, keeps the scope that says where each name came from, and raises the two
diagnostics a grammar can produce. `cargo run --example kotlin-tree -p read-compose -- file.kt` prints a
file's real tree, which is faster than guessing what a grammar calls a node.

## A feature as a package

`weft pack` writes each target's generated output as that ecosystem's own package, so a team can
take a feature without taking Weft:

```
packages/
  ios/      Package.swift, Sources/Weft/*.swift, README.md, weft/
  android/  build.gradle.kts, src/main/kotlin/weft/generated/*.kt, README.md, weft/
  web/      package.json, src/*.vue, src/index.ts, README.md, weft/
```

What the manifest says is the emitter's knowledge — only whoever writes Swift knows what a
`Package.swift` says — so a target added from outside describes its own package the same way it
describes everything else.

Three things travel with every package:

- **The generated source**, where that ecosystem's build expects it rather than where the project
  places it in its own tree.
- **A README** naming what the application around it supplies: every adapter the project declares,
  and `weftImageLoader`, which is how a picture from a URL is loaded. A package is usable with no
  Weft, not with nothing at all, and what it needs is written down rather than found out at the
  first build.
- **`weft/`** — the Weft sources the package was generated from. `weft add <package>` takes those
  into another project, which then generates for its own targets rather than inheriting somebody
  else's output. `weft remove <name>` takes one back out.

`tools/verify-pack.sh` is the gate: a packed Swift package compiles with the Weft binary off
`PATH`, the npm package resolves its own entry point, and a second project takes the sources from
a package and generates its own output.

## A target in another language

An emitter does not have to be Rust, and it does not have to be compiled into Weft. A project can
declare a command, and the build runs it:

```toml
[project]
targets = ["ios", "android", "web", "harmonyos"]

[extensions.harmonyos]
command = "./tools/harmonyos.py"
```

Weft runs the command once per ask, writing one JSON request on its input and reading one JSON
answer on its output. There are three asks:

| Ask | Weft sends | The extension answers |
| --- | --- | --- |
| `describe` | the protocol version | its target, file extension, touch target, output directory and toolchains |
| `emit` | one component, its siblings, the tokens and the configuration | the files it wrote |
| `emit-support` | the same without a component | the files a project needs once, such as its tokens |

The protocol version travels in every message in both directions. It goes up only when an
extension built for the old one would be wrong, never when a field is added: an unknown field is
one an older extension ignores. A version mismatch is named before anything is generated rather
than failing in the middle of a build.

`tools/extension-host/harmonyos.py` is a complete one in about ninety lines of Python, and
`tools/verify-extension.sh` is the gate that keeps this honest: it declares that extension in a
project, builds, and reads back what it wrote — with nothing in Weft recompiled.

For a tool that wants no protocol at all, the IR is versioned, typed and JSON-serialisable, and
`weft build --ir` writes it. A tool in any language can read that document and write whatever it
likes, with no dependency on Weft. The shape is published, not private.

## Vue, and everything built on Vue

The Vue target emits plain Vue 3 single-file components with `<script setup lang="ts">`, and
nothing framework-specific: no router, no store, no app-level import. That is what makes it work
unchanged in:

| | How it picks the components up |
| --- | --- |
| A plain Vite and Vue app | The generated directory, imported or auto-imported as you prefer |
| Nuxt | Point `[output] web` at `components/`, and Nuxt's own auto-import finds them |
| Quasar, Ionic Vue, Histoire, Storybook | Ordinary single-file components, imported as usual |
| Vitest and Playwright | Ordinary components, mounted as usual |

A component that needs something only one of those gives is an `extern`: declared in Weft,
written by hand there.

React and Svelte are not Vue, so they are separate targets rather than a setting on this one.
Each is an emitter of a few hundred lines against the same IR.

## An app's own primitives

Some apps do not draw with a framework's elements at all. The same components run in a browser and
in a native shell that has no `div`, so the app keeps one small set of primitives — a box, a word,
a picture — and writes every screen in those.

Weft arranges; what the arrangement is drawn with is the app's. A project names its own words for
the primitives and gets a target written in them:

```toml
[project]
targets = ["web", "shell"]

[output]
web = "src/weft/generated"
shell = "src/shell/generated"

[vocabulary.shell]
emitter = "web"
from = "../ui/primitives/index.js"

[vocabulary.shell.words]
box = "Box"
text = "Label"
image = "Picture"
```

The same component then reaches both: `web` in the framework's own elements, `shell` in the app's.

```vue
<HStack :spacing="space.sm"><Text :foreground="color.ink">{{ who }}</Text></HStack>
```

```vue
<!-- src/shell/generated/Said.vue -->
<script setup lang="ts">
import { Box, Label } from '../ui/primitives/index.js'
</script>

<template>
  <Box class="weft-said weft-hstack" :style="{ 'gap': 'var(--weft-space-sm)' }">
    <Label class="weft-text" :style="{ 'color': 'var(--weft-color-ink)' }">{{ props.who }}</Label>
  </Box>
</template>
```

Only the words the component actually draws with are imported. A primitive with no word keeps the
framework's own element, so an app with a box and a word and nothing else names only those two. The
primitives are `box`, `text`, `image`, `button`, `divider`, `list`, `scroll`, `slot` and `spacer`.

## The rule that keeps this honest

A target may only be added, never privileged. Everything Weft's own three targets use is public:
the IR, the token set, the adapters, the width classes, the diagnostics. If an emitter you write
needs something Weft keeps to itself, that is a gap in the published surface, and it is a bug.
