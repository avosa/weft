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

## The browser a gate asks

`tools/verify-native-web.sh` builds one page from the project's own generated token stylesheet,
opens it in a real browser in both appearances, reads the computed styles back and holds them to
what the design says. It is the first evidence a gate has that did not come from the compiler
alone. It is opt in: nothing downloads a browser, and where none is installed it says so and
stops, because a check nobody ran is a check that failed.

## What a release can show for itself

`weft report` gathers the lot: the compiler and the IR that wrote it, the targets, the cells, the
provenance of every number, what the contracts left unsaid, and each gate G1–G10 with its standing
and its evidence. Four of the ten are green from the compiler alone; the rest say what they are
waiting on, because a gate nobody ran is a gate that failed.

## The contract a component carries

`weft contract <Component>` writes what the component promises, read off the component rather than
declared beside it: geometry, spacing, type, colour, edges, states, motion, interaction,
accessibility and the width classes it adapts at. Every value is the token the design named, so
the contract says what was decided rather than what one device computed.

`weft contract --measured` adds what the component *did*: what it wanted at every cell the
project is held to. A size that never changes is not the same claim as an arrangement that never
changes, and the contract keeps the two apart.

A shadow is named by the token it is cast in, and a component that draws differently at a width
says which axes change there and whether the arrangement itself is written again.

Each primitive says which axes it speaks for — a word has a type and a colour, a rule has a
colour, a stack has neither — and the contract counts what was left unsaid on an axis a primitive
does speak for. A section a primitive has no axis for is never unsaid.

## The cells a component is verified at

Every component is drawn and pinned at each viewport the project names under `[[viewports]]` — a
name, a width and a height — and at the four a preview covers where it names none: a phone, a
tablet upright, a tablet on its side and a laptop. `weft doctor` lists them, and `weft compare`
holds every component to every one of them.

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

### More contrast

A layer with `theme = "light-contrast"` or `"dark-contrast"` gives a colour the form a reader who
asked for more contrast is shown; a colour with none keeps its base. SwiftUI reads the setting
with the appearance and follows it live; the web takes it under `prefers-contrast: more` through
the same doors the appearance comes through; Compose reads the device's own high-contrast setting
where the colour is read, so a change takes on the next drawing.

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

## What the emitters promise about layout

Each of these was found as one client drawing a shared component differently from the other two,
and each is held by the baseline, the conformance suite or a snapshot, so it cannot come back.

- **A fill along a stack is a weight.** A child told to fill across a row, or down a column, takes
  the room the others leave: `weight` on Compose, `flex: 1 1 0%` with the minimum size zeroed on
  the web, the layout's own share on SwiftUI. Two children both told to fill split the room.
- **A share along a stack is a weighted layout.** `width-share` and `height-share` are a fraction
  of the parent: along the stack's own axis a weight that eases over half a second on every target,
  across it a plain fraction of the fill.
- **A fill reaches up.** A stack holding something that fills is as wide as the room it is given;
  so is a stack holding a slot where it is layered, and a row or a column holding a spacer, which
  is greedy on every platform. On Compose the greed reaches up through the stacks above it: a
  column of rows that hold spacers takes a row's leftover room as a weight and a column's width as
  a fill, so what stands after it is still given its own size rather than drawn over.
- **A component call is an element.** What stands around a component on Compose is the same
  modifier chain an element carries: its weight, its nudge, its share, its ground, its padding,
  its shadow and its turn.
- **A grid child is a cell, and a choice is not.** On Compose each view written into a grid rides
  in an `item` of its own; an `if` stands outside the cells it chooses between, so an arm that
  draws nothing takes no cell and two views under one arm take two.
- **A turn that runs once starts at nought.** A nudge or an opacity keyed on a once-turn is gated
  by the turn's trigger, so a view sits where it belongs outside the moment it animates in.
- **A double tap is a handler.** `double-tap` on a button is answered on every target, emitted
  before the single tap on SwiftUI, through one gesture detector on Compose, and on a beat the
  web waits out.
- **Tokens are checked everywhere they are written.** A duration, a colour or a space named in a
  turn, a state's first value or a prop's default resolves against the project's tokens, and an
  unknown name is refused at build rather than failing in a client.
- **A root with no modifiers still takes the caller's.** The outermost element of a component
  always carries the modifier the call site hands it, even when its own source asks for nothing.
- **A slot is scoped, a measured stack centres, a layered child is positioned.** Content handed to
  a slot keeps the names it was written with; a stack given a measure along its own axis centres
  its children in it; a child layered in a box is placed, never flowed.

## What the emitters promise about styling

Every colour, length, corner, type style and duration a generated component draws comes from the
project's tokens, and nothing is left to the device. `tools/verify-styling.sh` reads the regression
baseline for every target and refuses a leak by line.

- **No platform theme.** Compose never reads `MaterialTheme`, dynamic colour or the content
  colour a parent set; SwiftUI never reads the accent colour or the semantic primary and
  secondary; the web never leaves a colour or a font to inherit inside a component.
- **A scroll gives way before its neighbours do.** A scroll inside a column takes at most the
  room left over, never the room its content wants: a weight that does not force a fill on
  Compose, and the permission to shrink on the web. A sheet whose rows scroll above a foot keeps
  the foot and the last row.
- **No system control.** A button is styled plain on SwiftUI and carries no indication on
  Compose; the web turns the user agent's own control off (`appearance: none`) and draws no
  user-agent focus ring in place of the contract's.
- **A word is read on its ground.** Text whose foreground and nearest named ground are tokens
  stands at least 4.5 to 1 apart in the light and in the dark (3 to 1 for a large or bold word,
  and for an icon's tint),
  or the build stops (`E0407`) with the ratio it reached. A translucent ground is not judged:
  what lies under it is the picture's, not Weft's.
- **No literal.** A spacing, padding, radius, colour or duration written as a number or a hex
  value is refused at build (`E0406`); a colour that the dark layer never names is refused too
  (`E0405`).
- **One focus look on every target.** A control a keyboard or a remote reaches wears a
  two-point accent ring: `:focus-visible` on the web, a border off the control's own interaction
  source on Compose, and the system's own ring on SwiftUI, which draws one for a focused button
  already.
- **One pressed look and one disabled look on every target.** A control dims to six tenths
  while it is pressed and eases back over a short ease-in-out, and sits at four tenths while it
  cannot be acted on: a button style on SwiftUI, an alpha read off the tap's own interaction
  source on Compose, `:active` and `:disabled` on the web. Hover stays the web's, because only a
  pointer hovers.
- **A named curve is the design's.** A `curve` token is four numbers — a cubic bézier — and an
  element that moves follows the one it is given: `timingCurve` on SwiftUI, `CubicBezierEasing` on
  Compose, `cubic-bezier` on the web. Without one a change eases in and out.
- **One curve per turn on every target.** A turn that goes round is even, one that comes back
  eases in and out on the cubic bézier CSS and SwiftUI both call ease-in-out, one that goes once
  settles like SwiftUI's spring at a damping fraction of 0.58; the web solves the same curves in
  script and Compose carries them as `WeftEase`. An eased change is ease-in-out and a moving share
  ease-out everywhere.
- **The order a reader walks a screen is the design's.** `a11y-order` is a sort priority on
  SwiftUI and a traversal index on Compose, higher met first on both. A browser reads the page in
  the order it is written, so there the number is carried as `data-weft-order` and the document's
  own order stands.
- **Bold text is followed where a platform has it.** A reader who asked for bold text gets every
  weight one step up the scale on iOS, which Compose does itself when it resolves a font. A
  browser has no such setting, which is the one deliberate difference here.
- **Space written after a size is around it.** A box framed and then padded is the frame plus
  the padding on every target: the order a component is written in is the order it is drawn in,
  and a browser is told the stated size is the content's so it agrees.
- **A line is as tall as the design says.** A typography token's line height is the height of
  every line, the first one included, on all three: CSS and Compose give it by themselves, and
  SwiftUI is given the difference between the design's line and the face's own, shared above and
  below.
- **Type follows the reader's setting.** A style's size is scaled by Dynamic Type on SwiftUI
  (body for body), is `sp` on Compose, and is `rem` on the web, so the text size a person chose
  on their device or in their browser reaches every word; a font asked for by points alone on
  SwiftUI never followed it.
- **A row that wraps is one layout.** `Flow` breaks onto the next line at its edge on all three:
  a `Layout` on SwiftUI, Compose's wrapping row, `flex-wrap` on the web. It takes the width it is
  offered and reports what its children take, so a bubble around a short line hugs it rather than
  collapsing.
- **One rule and one waiting mark on every target.** Each is drawn in the `foreground` it is
  given. A `Divider` with none is drawn in `color.separator`
  on all three, where SwiftUI's own separator, Material's outline and the browser's `currentColor`
  were three greys; a `Progress` is Weft's own ring, three quarters of a circle two points wide
  with round ends going round every 800 milliseconds, in its foreground or in `color.ink`, where
  each platform's indicator had its own shape, size and colour. A project whose tokens name
  neither colour is refused (`E0408`) rather than handed the device's grey.
- **The type family is the token's.** A typography token that names no family draws the
  platform's own face on every target, which is the one deliberate native difference; one that
  names a family is drawn in it everywhere.

## Surfaces

| Surface | What it is |
| --- | --- |
| `weft` | The command line: init, check, build, dev, audit, inspect, render, compare, import, eject, transfer, fmt |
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
