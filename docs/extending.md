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
ios = "GossAvatar"
android = "GossAvatar"
web = "GAvatar"
harmonyos = "GossAvatar"
```

Any key in an adapter that is not `kind` or `doc` is a target identifier, so a new target needs
no change to Weft to be adapted for.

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

## Writing an emitter outside Rust

The IR is versioned, typed and JSON-serialisable, and `weft build --ir` writes it. A tool in any
language can read that document and write whatever it likes, with no dependency on Weft at all.
That is the escape hatch for a platform Weft will never cover: the shape is published, not
private.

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

## The rule that keeps this honest

A target may only be added, never privileged. Everything Weft's own three targets use is public:
the IR, the token set, the adapters, the width classes, the diagnostics. If an emitter you write
needs something Weft keeps to itself, that is a gap in the published surface, and it is a bug.
