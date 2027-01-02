# Changelog

Weft is pre-release and unversioned. Entries land under Unreleased until the first version is
cut, which happens when the first application adopts Weft.

## Unreleased

### Fixed

- **A component that asks for a width class keeps its own height on iOS.** The reader was a
  geometry reader wrapped around the content, which has no height of its own, so every such
  component collapsed wherever a parent sized itself to what it held. The width is now read
  behind the content instead, which leaves the content to say how tall it is.
- **A spacer adds nothing of its own on iOS.** SwiftUI gives one a least length, so a stack
  holding only a spacer came out eight points taller than the same stack on the other targets.
- **A length written as a plain number, or taken from a property, reaches the layout.** The
  solver asked the design for a token first and gave up when there was none, so a chip's own
  padding and every size a caller decides were dropped — a row measured as though nothing had
  been said about it.
- **What is drawn over something takes that thing's size.** An overlay was measured among the
  children it is drawn over, so a tile with a mark in its corner measured as tall as the tile
  and the mark together.
- **Space said after a fill is inside it.** Padding written after a size is space around that
  size, but only where a number was said: counted after a fill it made a docked chip half as
  tall again as it is drawn.
- **Bold text reaches every word on iOS.** A weight written by name ignored the reader's Bold
  Text setting the way a size in points ignored Dynamic Type; every weight now moves one step up
  the scale when it is asked for, so the difference a design draws between a name and the line
  under it survives the setting. Compose applies the same adjustment itself when it resolves a
  font; a browser has no such setting.
- **Text follows the reader's type setting on every target.** SwiftUI's `Font.system(size:)`
  never followed Dynamic Type, so every word Weft drew on iOS ignored the size a person chose;
  a style's points are now scaled the way the body style is, and re-read when the setting
  changes. The web's sizes are `rem`, so the browser's text size reaches them too; Compose
  already scaled.
- **A column of spacer rows no longer swallows its trailing sibling on Compose.** A stack whose
  rows hold spacers is greedy across on every platform; Compose measured it unweighted, so a
  conversation row's time and count were drawn under the camera that followed them. The greed now
  reaches up through the stacks: a weight in a row, a fill in a column.

### Added

- **`weft simulate` drives every moment a component has.** Held still, caught at four points of
  a turn, and each piece of its own state at the other value: each moment is resolved and placed,
  and what every control tells assistive technology is read back from it with the size a finger
  has to hit. With `--check` a control nobody can name or nobody can hit is a failure, and a
  control a project has answered for is named in `simulate.allow` with its reason. It runs in the
  gate. A turn now reads as the number it is at that moment, so a component that moves is drawn
  at rest rather than not drawn at all.
- **SwiftUI lays it out where the solver said it would.** A measuring programme is written from
  what the solver drew, compiled against the project's own generated Swift with the solver's own
  stand-ins, and run through SwiftUI's layout engine; every size is held to what the solver says,
  and a difference somebody looked at is named in an allowed file with its reason rather than
  skipped. It found five faults on its first run, all of them fixed above.
- **A browser lays it out where the solver said it would, and the width classes reach the page.**
  The geometry half of the harness opens each component's own snapshot under the project's own
  stylesheet at every cell and holds what the browser measures to what the solver says. It found
  its first fault immediately: the token overrides for a width class were written as container
  queries on the root, which nothing can ever match, so a browser drew a phone's values on a
  laptop while every other target drew the laptop's. They read the window now, as the stylesheet
  already did. A difference that is the measurer's own approximation is named with its reason in
  `tools/native-preview/web/allowed` and counted out loud; nothing is skipped silently.
- **Space written after a size is space around it, on the web as well.** A box framed and then
  padded is the frame plus the padding: SwiftUI and Compose both draw it that way, and a browser
  took the padding out of the stated size instead, so a pull's three dots came out half as tall
  in a browser as on a phone. The generated style says whose the size is now. The solver learnt
  the same rule, per axis: an axis nobody sized already counts the space around it.
- **A line of text is as tall as the design says on SwiftUI too.** A line set at one and a third
  of its size is taller than the face's own, and this platform gave a single line the face's
  height and nothing else: every other target gave the first line the design's height, so the
  same row came out shorter on a phone than in a browser. The difference is shared above and
  below the line, where a line box puts it. Measured through SwiftUI's own layout engine against
  the solver, the first application went from a hundred and twenty agreements to a hundred and
  forty-eight.
- **A size written as a token reaches the solver.** A width or a height given a token — a ring
  twenty-four points across, a tile as wide as a step of the scale — evaluated to nothing at all,
  so the solver measured whatever was inside it instead: a ring measured the nine-point hole it
  was drawn around. Every component of the first application now measures in a browser exactly as
  the solver says: two hundred and twelve agreeing, none disagreeing, none left unmounted.
- **A loop's items belong to the stack that holds them.** Drawn as a stack of their own they ran
  down whatever held them, so three pips five points tall measured fifteen and a row of story
  bars measured a column. They are children of the stack the loop sits in now, as they are on
  every target, and a browser agrees with the solver about both. The harness found this: a
  hundred and thirty-two components measured in a real browser, none disagreeing, eight differing
  for a reason written down beside them.
- **What the application draws is not measured here.** The geometry report says which components
  hold something the application owns, and the harness leaves those to it: comparing its own
  stand-in against the solver's is two guesses held to each other, not a gate. Over the first
  application that is a hundred and twenty-four components measured and agreeing, sixteen to read
  through, and a hundred and forty-two that are the application's to answer for.
- **A stand-in names the token a prop defaults to.** A property whose default is a text style,
  a colour or a length was stood in for by a made-up number, so the solver drew a component in
  whatever face it reaches for rather than the one written — and a harness mounting the same
  component drew a third thing. The stand-in is the token now, on both sides, and `weft report
  --fixtures` writes it so a harness mounts what the solver measured.
- **A browser reads the tokens back.** The first harness a gate can ask: one page built from the
  project's own generated stylesheet — a swatch per colour, a line per text style — opened in a
  real browser in both appearances, read back through its computed styles and held to what
  `weft report --expected` says the design decided. Over the first application it reads sixty-seven
  colours in both appearances and thirteen text styles, and they all hold. It is opt in, and
  where no browser driver is installed it says so and stops rather than passing quietly.
- **A release carries its evidence.** `weft report` writes what a project can show for itself:
  which Weft and which IR wrote it, the targets, the cells every component is held to, how the
  numbers were arrived at, what the contracts left unsaid, and every gate G1–G10 with where it
  stands and what produced that standing. A gate waiting on a device says so rather than being
  left out, because a gate nobody ran is a gate that failed.
- **A scroll gives way before its neighbours do.** Inside a column a scroll takes at most the
  room left over rather than the room its content wants: on Compose it carries a weight that does
  not force it to fill, and on the web it is allowed to shrink (`min-height: 0`), which a flex
  child is not by default. Without this a sheet whose rows scroll above a foot pushed the foot
  off the bottom and the last row could not be reached — the reader scrolled and the list ended
  early.
- **The contract is measured, not only promised.** `weft contract --measured` resolves and places
  a component at every cell the project is held to and says what it wanted at each, so a contract
  carries what a component does beside what it says. A size that never changes is not the same
  claim as an arrangement that never changes — a row whose arrangement is fixed still takes the
  width it is given — and the two are carried apart. Over the first application: sixty components
  come out the same size at every width, and forty-two of those had never said so.
- **The contract says what a shadow is cast in, and what differs at each width.** A shadow's
  colour is a token like any other, counted and named; and a component that draws differently at
  a width now says which axes change there — spacing, colour, type, edges, geometry — and where
  the arrangement itself is written again rather than a value inside it. Over the first
  application: sixty components are confirmed the same at every width, one says anything
  different at any width, and the rest have never been asked.
- **Every primitive says which axes it speaks for.** A word has a type and a colour, a rule has
  a colour, a stack has neither; a section a primitive has no axis for is not a section it left
  unsaid. `weft contract` counts what each primitive left unsaid on an axis it does speak for, so
  a component drawing with the platform's own defaults is a number a reviewer reads rather than
  something nobody notices. It is a report and not yet a refusal: a word whose colour the caller
  paints is a deliberate inheritance, and the count is where that conversation starts.
- **A component carries its contract.** `weft contract` writes what a component promises, in the
  words the design is written in: how large it is and how it fills, what it holds apart, every
  colour it paints with, its hairlines and corners, the states it draws differently, how long it
  moves for and along what curve, what can be acted on, what it tells assistive technology, and
  the widths it says anything different at. Tokens rather than numbers, because a number is a
  value at one width on one device and a token is what the design decided. It is the artefact a
  report quotes, a reviewer reads and a capture is held against.
- **Nothing the dialect draws goes unpinned.** The conformance suite refuses a primitive or an
  accessibility field no component exercises: what nothing draws is what no reader, author or
  emitter is held to, and the three could disagree about it while the suite said they agree. It
  found two on its first run — what a thing reads as right now, and a group read as one thing —
  and both are written three ways now.
- **More contrast reaches Android too.** A colour given a higher-contrast form is drawn in it
  when the reader has asked for more contrast, on all three targets now: Android keeps the
  setting as a secure one rather than a configuration, so it is read where the colour is, and a
  change takes on the next drawing. A colour given no such form keeps what it has.
- **The browser draws no control of its own.** A generated control turns the user agent's own
  button off, so it wears the contract's shape on every browser rather than grey and rounded on
  one and square on another under the very tokens that said what it should look like. The styling
  gate refuses a stylesheet that never turns it off.
- **The matrix is a checked-in set.** A project names the viewports every component is drawn and
  pinned at — `[[viewports]]` with a name, a width and a height — and is held to the four a
  preview covers where it names none. `weft doctor` lists them. A phone on its side, a fold or an
  ultrawide is a line in the config rather than a number in the compiler.
- **Every width class is pinned, and the pictures are of something.** `weft compare` draws each
  component at the four viewports a preview covers rather than at the phone alone, so a layout
  that only holds at one width fails here. Five things the development painter could not draw are
  drawn now: a prop's own default stands in for it, a number a component lays itself out by
  stands in as a size rather than a point, a component drawn through keeps its own size and
  ground, a run of whole numbers is walked, and what a component works out for itself — its
  state's first value and every derived value — is worked out. A ratio sizes the other way round
  from whichever dimension the layout settled. Fourteen of goss's components pinned pictures of
  nothing before this; none does now.
- **The order a reader walks a screen.** `a11y-order` says which element a screen reader should
  meet before the rest, whatever order the markup takes: `accessibilitySortPriority` on SwiftUI
  and a traversal index inside its own group on Compose. A browser walks the page in the order the
  page is written and no attribute moves a reader without moving the keyboard with it, so the web
  carries the number as a data attribute and leaves the walk to the document — the one deliberate
  difference, said rather than silently dropped.
- **A curve a design names.** A `cubicBezier` token group joins the others: `WeftCurve.brisk` is
  one bézier written once and drawn as `timingCurve` on SwiftUI, `CubicBezierEasing` on Compose
  and `cubic-bezier` on the web. An element that moves follows the curve it is given and eases in
  and out without one, so the motion section of the contract is now tokens end to end — how long,
  and along what.
- **A row that wraps, on every target.** `Flow` lays its children across and breaks onto the next
  line at its edge, like words in a paragraph: a `Layout` Weft writes on SwiftUI, Compose's own
  wrapping row behind the one opt-in the support file takes, and `flex-wrap` on the web. The
  solver wraps too, so a pinned render shows the lines. An application that wanted one wrote it
  three times, in three shapes.
- **One waiting mark on every target.** `Progress` (`ProgressView()` in Swift,
  `CircularProgressIndicator()` in Kotlin) is Weft's own ring, three quarters of a circle two
  points wide with round ends going round every 800 milliseconds, twenty points across unless
  sized, in its foreground or in `color.ink`: `WeftProgress` on SwiftUI and Compose, an inline
  arc on the web. Each platform's indicator had its own shape, size and colour, and an app that
  waits in thirty places waited thirty ways.
- **A waiting mark keeps the colour it is given on SwiftUI.** The tint was written only where the
  element named none, so a mark given an accent was drawn in the ink instead.
- **A rule and a waiting mark take the colour they are given.** Either falls back to a token —
  `color.separator` and `color.ink` — only where the element names no foreground of its own, so a
  project whose hairline has another name says it on the element instead. SwiftUI colours a rule
  by drawing the colour over it, which the Swift reader now reads back as that foreground.
- **A rule is drawn in `color.separator` on every target.** SwiftUI's own separator, Material's
  outline variant and the browser's `currentColor` were three greys; a project whose tokens name
  neither that colour nor the ink a waiting mark falls back to is refused with `E0408`.
- **Two more appearances, for a reader who asked for more contrast.** A token layer with
  `theme = "light-contrast"` or `"dark-contrast"` gives a colour its higher-contrast form; a
  colour with none keeps its base. SwiftUI reads the setting with the appearance and follows it
  live, the web takes it under `prefers-contrast: more`, and Compose, which has no such setting
  to read, draws the base forms.
- **`weft inspect` writes a component as the preview resolves and places it.** Every piece with
  its identity, what it is drawn in, what it tells assistive technology and where it ended up, as
  JSON for an editor, an agent or a person.
- **`weft compare` holds every render to its pin.** Each component, light and dark, is drawn by
  the development painter and compared with the digest pinned for it under `renders/`; a moved
  picture is written beside its pin for somebody to look at, and `--bless` pins what is right.
  The regression baseline is pinned and the gate compares it.
- **`weft render` draws a component.** One component at a width and an appearance goes through
  the development solver and painter to a PNG, and the audits say what they found about it: an
  overflow, an unreachable control, a word too close to its ground. The image is the painter's
  approximation and says so; a phone's pixels are a platform harness's answer.
- **`weft doctor` counts the higher-contrast forms.** Beside how many colours differ in the
  dark, it says how many carry a form for a reader who asked for more contrast.
- **A focused control wears a ring on Compose too.** A keyboard or a remote reaching a control
  lights a two-point accent ring, the one the web's `:focus-visible` draws and SwiftUI draws
  itself; Compose showed nothing, since its default indication is left off.
- **The chosen one says so on every target.** `a11y-selected` bound to a state (`.isSelected`
  under a condition in Swift, `selected = on` in a Compose semantics block) reaches a screen
  reader as selected on SwiftUI and Compose and as pressed or selected on the web.
- **A heading is one on every target.** `a11y-heading` on a text (`.accessibilityAddTraits(.isHeader)`
  in Swift, `heading()` in a Compose semantics block) is read and written by every reader and
  author, and a screen reader lists and jumps between headings on SwiftUI, Compose and the web
  alike.

### Changed

- **A word is read on its ground, or the build stops.** Text whose foreground and nearest named
  ground are both tokens is checked at 4.5 to 1 in the light and in the dark, 3 to 1 where the
  word is large or bold and for an icon's tint, and a word standing closer fails the build with
  the ratio it reached (`E0407`). A translucent ground is not judged.
- **One pressed look and one disabled look on every target.** A control dims to six tenths
  while pressed and eases back, and sits at four tenths while it cannot be acted on, on SwiftUI,
  Compose and the web alike; the plain SwiftUI style dimmed by its own amount, Compose showed
  nothing, and a disabled control looked enabled on two of the three.
- **One curve per turn on every target.** A turn that goes once settles like SwiftUI's spring
  on Compose and the web too; one that comes back eases in and out on the bézier CSS and SwiftUI
  both call ease-in-out; one that goes round is even. An eased change is ease-in-out and a moving
  share ease-out on every target, where Compose drew its own fast-out-slow-in and the web its
  default ease.
- **A spacing, padding, radius, colour or duration is a token, never a literal.** A number or a
  hex value written in one of those positions is refused with `E0406`, and the message names the
  token that holds the same value where one exists. A width or a height may stay a number: a
  fixed size is geometry, and the width rules hold it.
- **A colour with no dark form fails the build.** Every colour is drawn in both appearances, so
  a base colour the dark layer never names is an error (`E0405`) rather than a note from
  `weft doctor`; a colour that is deliberately the same in the dark says so by naming the same
  value there.

### Fixed

- **A share of nought along a Compose row no longer throws.** A `width-share` along a row is a
  weight on Compose, and Compose refuses a weight of nought where SwiftUI and the web draw a
  stretch of no width; the weight now floors a hair above nought, which is nothing to the eye.
- **A stack holding a spacer fills along its own axis on the web.** A spacer is greedy on SwiftUI
  and Compose, so a row with a title, a spacer and a close puts the close at the far edge; the
  browser's flex item hugged unless told, and the close sat beside the title. The emitter now
  widens such a row and heightens such a column when nothing else sized it.
- **A component call stands in a row the way an element does.** On Compose a component written
  into a stack took only its sizes: no weight along the stack, no nudge, no share, no ground. Two
  components filling a row left the second nothing to draw in, and a nudge on one went nowhere.
  The call now carries the same modifier chain an element carries.
- **A choice in a grid stands outside the cells it chooses between.** Compose wrapped each child
  of a grid in an `item`, the `if` included, so an arm drawing nothing still took a cell and two
  views under one `if` shared one. The emitter and the author now write the choice around the
  cells, one cell a view.

### Added

- **A share of the parent**, which is what a bar that fills is and nothing else: `width-share` and
  `height-share` take whatever fraction a component was given, so the share is a prop rather than a
  measurement. `SwiftUI` reads the length from its container, Compose takes a fraction of the fill
  and the web a percentage.

### Fixed

- **A corner alignment reached both natives and the web as a word they do not use.** A box aligned
  at `bottomLeading` came out as `Alignment.BottomLeading`, which Compose does not have, and as
  `align-items: bottomLeading`, which a browser ignores. Compose names a corner by its vertical edge
  then its horizontal one, and the web needs two properties for it.
- **A weight of 800 had no name on `SwiftUI`.** Its scale is named differently from the web's: what
  the rest of the world calls extra-bold is `heavy` there, and there is no extra-light either, so
  any token at those weights failed to compile.

- **A spacer in a box asked for a weight it cannot have.** `weight` belongs to a row or a column; a
  box has no room left over, so there a spacer fills.
- **A fraction reached Kotlin as a name.** The `f` suffix belongs on a literal, so a bound one came
  out as `sharef`; anything that is not a literal is told it is a `Float` instead.

- **A gradient is a token**, like a colour or a text style: a direction a reader can name and the
  colours it runs between. It is written as a `LinearGradient` on `SwiftUI`, a `Brush` on Compose
  and a `linear-gradient` on the web, and it goes wherever a fill goes. A `background` takes one; a
  word does not, because Compose draws a word in a colour and has no brush to give it.

- **A prop may default to a token**, not only to a literal: `var tint: Color = WeftColor.irisDeep`
  is as much a value a caller may leave out as `var compact: Bool = false` is. Without it a
  component that takes a colour forced every call site to name one.

- **A component can draw the children a caller passes**, with a `Slot` where they go: a
  `@ViewBuilder` property on `SwiftUI`, a composable parameter on Compose, a `<slot />` on the web,
  and a block at every call site. A row with a switch at its end, a shell around whatever it wraps,
  a menu line with a value: all of them are one component now rather than one per ending.

- Diagnostics shared by every surface: byte spans, a line table, the error-code registry and the
  renderer that quotes the line and names the fix.
- `weft.config` and `weft.lock`: toolchain profiles, the reference platform, output paths,
  automatic version detection from `Package.swift`, Gradle version catalogs and `package.json`,
  and a digest that notices when a lock has gone stale.
- The compatibility policy as a table: the current stable toolchain and the previous major, with
  bounds compared at the precision they are written with.
- `weft explain` and `weft doctor`.
- The Weft IR: five width classes with no gap between them, responsive values that inherit from
  the next smaller class, the type system, a closed expression grammar with binding resolution,
  the view tree with ten primitives, the component signature, light and dark on every value that
  needs it, and a versioned envelope with a migration chain.
- Design tokens in the DTCG 2025.10 format: groups with inherited types, aliases with cycle
  detection, composite text styles, and every spelling of a colour, a length and a duration.
- Token layers, so a dark file and a per-width file are declared once in `weft.config`, and a
  colour that is the same in light and dark is reported.
- `examples/tokens`, a working token set in all three layers.
- The toolchain: the Rust version pinned in one file, fetched by the digest the release channel
  publishes, installed either into a Nix shell or into a project-local prefix by one command on a
  machine with neither Rust nor Nix.
- Git hooks running the gate, a commit-message check, and a shell-script check.
- The Vue reader: the single-file component splitter, the template subset with its six
  directives, `<Adaptive>` with a slot per width class, values written per class, and
  `<script setup>` read through the same Rust parser Vite's bundler uses.
- The expression lowerer, which accepts the grammar every platform can write and reports
  anything else by name, with the alternative that would have worked.
- The check pass: name resolution with loop shadowing, the subset, accessibility, the width
  rules and the phone-only warning. The resolve pass: every token exists and fits where it is
  used.
- Adapters, marked brand, platform or extern, each naming what a component becomes per target.
- Targets and authoring languages as open identifiers rather than a closed list, so a new
  platform, a second framework on an existing one, or a new language to author in is a crate that
  registers itself.
- The reader and emitter traits, and the registry a build consults. `weft targets` prints what a
  build carries.
- Output directories and adapter symbols keyed by target, where a framework falls back to its
  platform's symbol, so `web-react` uses the `web` component until a project names its own.
- The reference target has to be one the project generates for, reported by name when it is not.
- `weft check`, which reads every component and runs every rule without writing anything.
- The shared emitter layer: the writer, the generated-file header naming the Weft and IR
  versions, and the token names every target spells alike.
- The `SwiftUI` emitter: view structs with their props and state, real `SwiftUI` components,
  tokens as enums carrying light and dark, a width reader built on `GeometryReader` that keeps
  the real width iOS throws away, the platform's minimum touch target, and previews at every
  required width class in both appearances.
- A token that varies by width class is generated as a function of it, and using one makes a
  component read the width, so the two can never fall out of step.
- `weft build`, with `--ir` to write the intermediate representation, `--dry-run`, and `--check`
  to fail when anything on disk is not what this Weft would write.
- `tools/verify-ios.sh`, which compiles the generated `SwiftUI` against the real iOS SDK with the
  previews included. The gate runs it, and skips it where there is no Xcode.
- The Compose emitter: composable functions with their parameters and state, real Compose
  components, one fixed modifier order, tokens as objects resolving against the appearance the
  system reports, a width reader built on `BoxWithConstraints`, the platform's minimum touch
  target, imports for exactly what a component uses, and previews at every required width class
  in both appearances.
- `tools/verify-android.sh`, which compiles the generated Compose with `kotlinc` against
  stand-ins for the slice of Compose it touches, so the check needs no Android SDK.
- The Vue emitter: plain single-file components with nothing framework-specific in them, real
  elements with one class each, one stylesheet rather than per-component styling, tokens as
  custom properties in both appearances, container queries so a component adapts to the space its
  parent gives it, the larger of the two native touch minimums, and a reduced-motion rule.
- `tools/verify-web.sh`, which compiles the generated Vue with Vue's own single-file component
  compiler, so a parse Weft is happy with and Vue is not cannot slip through.

- `weft init`, which looks at what a project already is, writes one configuration file, and
  leaves a component that passes every rule. A Nuxt project is written into the directory Nuxt
  already scans.
- `weft dev`, which watches the sources, the tokens, the adapters and the configuration, and
  regenerates as they change.
- `weft audit`, read-only, which reports what fraction of an existing codebase reads cleanly and
  what stopped the rest, by diagnostic, most common first.
- `weft eject`, which takes a generated file out of Weft's hands as ordinary code.
- `weft transfer`, `weft fmt` and `weft upgrade`.
- `weft build --target` and `--out`, so a build tool that sandboxes its writes, as `SwiftPM`
  does, can hand Weft a directory it owns.
- The build plugins: a `SwiftPM` build-tool plugin, a Gradle plugin with a cacheable task, and a
  Vite plugin that watches the shared sources and passes Weft's own diagnostics through. Each
  finds `weft.config` by walking up, and each uses the binary `WEFT` names, then the
  project-local toolchain, then `PATH`.
- `weft lsp`, one language server for every editor, publishing the same diagnostics the terminal
  prints, help line and all.
- `tools/verify-plugins.sh`, which compiles and runs the `SwiftPM` plugin through a consumer
  package, type-checks the Vite plugin against Vite's own types, and compiles the Gradle plugin.

- The compiler as `WebAssembly`, behind four functions: reserve, compile, read the length, read
  the answer. Rust owns both buffers and tells the page where they are, so nothing on the Rust
  side of that boundary is unsafe.
- The playground: a page that shows a component beside its three outputs, with every diagnostic
  and its long form underneath, running the same core the command line does.
- `tools/build-playground.sh`, `tools/verify-wasm.sh` and `tools/unsafe-check.sh`, which proves
  no unsafe block exists anywhere and that the lint is allowed only where the ABI needs it.

- `read-tree`, the reading side shared by the two tree-sitter languages: a node wrapper that
  finds children by kind or field, a scope that records where every name came from, and the two
  diagnostics a grammar can raise.
- The `SwiftUI` reader. A `struct` conforming to `WeftComponent` declares props from its stored
  properties, events from its closures, state from `@State`, and computed values from its
  computed properties; its `body` is read as views, modifier chains, conditionals and `for` loops.
- The Compose reader. A `@Composable` function that is not a `@Preview` declares props from its
  parameters, events from its function parameters, and state from `remember { mutableStateOf }`;
  its body is read as calls, modifier chains, `if` expressions and `items` loops.
- The conformance suite. The same component written in Vue, `SwiftUI` and Compose has to read as
  byte-identical IR, with the spans and the source cleared. `Greeting` covers text, tokens, state
  and events; `Roster` covers a conditional, a loop, a key and an accessibility label. A reader
  that drifts fails here before an application sees a difference.
- `cargo run --example kotlin-tree -p read-compose`, which prints a Kotlin file's grammar shape, for
  checking a reader against the real tree rather than against an assumption about it.

- `author`, which writes a component back out as source a person edits, in any of the three
  languages. An emitter writes code for an application to run; this writes code to be changed, so
  a token is `color.ink` rather than a resolved value and nothing about previews appears. Every
  writer round-trips: authoring a component and reading the result gives the IR it started from,
  and that is a test rather than a claim.
- Distribution. `tools/weft-sync` installs the release a project pins into `.local/weft`, where
  all three build plugins already look, on a machine with no Rust. The same thing exists in each
  ecosystem's own idiom: `npx weft-sync` from `@weft/vite`, a `weftInstall` Gradle task, and a
  `weft-install` `SwiftPM` command plugin. Every archive is verified against the digest published
  beside it, or against one a team pinned in `weft.lock` under `[binaries]`, and a mismatch stops
  the install.
- `.github/workflows/release.yml`, which builds a binary for every supported host on a `v` tag,
  with the digest beside each archive and the installer published with them.
- `tools/verify-install.sh`, which packages a release from the binary this checkout builds and
  runs all three installers against it, including the case where the digest does not match.
- `tools/workflow-check.sh`, because a workflow that does not parse fails on the first tag.
- `weft doctor` says which release the project pins and whether the running binary is that one.
- Width-class snapshots. Every generated component is rendered at all five classes by Vue's own
  server renderer and compared with `snapshots/web`, so a change in what a layout decision does
  shows up as a diff rather than as a surprise. `tools/snapshot-web.sh --bless` rewrites them.
- `weft import`, which turns a component an application already has into a Weft source, in its own
  language or another one, with `--as`, `--dry-run` and `--into`. The written source is read back
  and compared before anything reaches the disk, so an import that would lose something fails
  instead of quietly dropping it.

- The `SwiftUI` and Compose readers read a value per width class, written
  `weftWidth.pick(compact: …, expanded: …)`, and a structure per width class, written as a `switch`
  or a `when` over the width. All three languages now express everything the IR holds, which is
  what "three equal authoring languages" has to mean. The conformance suite covers it.
- `by-window` is honoured on every platform. The window's width is a different measurement from
  the parent's, so each platform gets a second reader for it: the window scene on iOS, the
  configuration on Android, and the window's resize on the web. Until now the flag was read from
  the source and then ignored.

- `[models]` in `weft.config`: where the app's model types come from, per target. A model type is
  the app's and every platform names its own module for it, so the project says all three once and
  each emitter writes the import its target needs. The Compose emitter wrote no model import at
  all before this, which only compiled when the model happened to share the generated package.
- E0309: comparing a value of a fixed set of names with a name it cannot hold. Weft wrote that
  comparison out faithfully on all three platforms, where it was always false, and a typo in a case
  is the usual way one is written.
- A prop of a fixed set of names is expressible in all three languages: a union of string literals
  in Vue, a nested `enum Size: String` in Swift, an `enum class Size` in Kotlin. The cases are read
  from any of them and written back into any of them, so an enum prop now survives a transfer.
- `weft import` takes a directory as well as a file, so a team moves a codebase across in one
  command: everything that reads cleanly is imported, and what stopped the rest is counted by
  diagnostic.
- Using another component is checked against its contract: a prop it does not declare, a required
  prop that is not given, and a handler for an event it does not report are each named with the
  ones that do exist. A circle of components that use each other is named before anything draws
  forever. Four codes, E0305 to E0308.
- A component may use another component in the project. Its props are the attributes and its
  events are the handlers, and each target writes the call its own way: a `SwiftUI` initialiser, a
  composable call, and a Vue component imported from the file beside it. Until now only an adapter
  could be used, so a design system written in Weft could not build on itself.
- A component's documentation is read in every language and written into every target: the `///`
  above a struct, the `/** … */` above a composable, and the comment a Vue script opens with. It
  was declared in the IR and filled by nobody, so a documented component arrived undocumented.
- `tools/vite-watch.ts` drives the Vite dev server's watcher: a source is changed and the generated
  file has to change with it. That was the one path no check reached.
- `tools/verify-plugins.sh` now runs the Gradle task and a real Vite build against a project and
  reads the generated source back, rather than only compiling the plugins. A second Gradle run has
  to report nothing to do, which is what the declared inputs and output are for.
- `weft init --language swift` and `--language compose`, so a team adopting Weft from an iOS or
  Android codebase starts from a component in the language they already write. The starter is the
  same component in all three, and it passes every rule whichever one is picked.
- `registry`, the one list of what a build carries. The command line, the language server and the
  `WebAssembly` build all ask it, so none of them can drift from the others on what Weft reads.
- `conformance/gallery` and `conformance/signature`, which cover the rest of the subset in all
  three languages: every primitive that takes children, an image, a divider, a spacer, a scrolling
  container, the accessibility attributes, every width form, a conditional chain, and the whole
  component signature with a list, an optional, state and a derived value.
- The `SwiftUI` check builds the example's model as a real Swift module, so a generated import
  that does not resolve fails the gate the way it would fail an app.

- A component with no props declares none in Vue, rather than `defineProps<Record<string, never>>()`,
  which Vue's own compiler cannot resolve.
- **`@Composable` on a generated token read as an annotation on a property with no body**, which
  Kotlin refuses. It is the getter's, `@get:Composable`, and the real Android compiler is what said
  so: a stub permits the annotation anywhere.
- `[adapters]` in `weft.config`: where each target finds the app's own components. The web imports
  a component from a path, so the generated Vue now imports each adapter it uses; iOS and Android
  find one in the module or package they are already in and name nothing.
- A hairline: `border` takes a colour and `border-width` the thickness, drawn in the shape the
  element's corners already have, so a rounded card gets a rounded edge. Every card in a real
  design system has one, and Weft had no way to say it.
- `[translations]` in `weft.config`: where each target imports the app's own `t` from. A target
  with no entry is one where the helper is already in scope, as it is in an app's own Swift module.
- A prop Weft calls optional is omittable in the generated `SwiftUI` too, as a `var` with a default:
  a `let` with one is left out of Swift's memberwise initialiser altogether.
- A derived value's type is worked out from its expression, so a boolean one is no longer declared
  as text. Comparisons and logic are boolean, the ten calls are what they return, and arithmetic is
  whole only when both sides are.
- Text drawn from a value that may be absent falls back to nothing, rather than drawing
  `Optional("x")`, `null` or `undefined` onto a screen.
- A translated phrase in the IR: `t("key")`, and `t("key", holes)` where the phrase names holes.
  Every client already carries the same `t`, so each target writes the call it already makes, and
  Weft never translates anything itself: the catalogue is the app's and so is the reader's language.
  Over a thousand files across the three clients call it, so nothing real could be shared without
  this.

### Added

- **A height**, on both axes' terms: `fit`, `fill`, a maximum and a fixed value, read from
  `.frame(height:)`, `Modifier.height`, and `height` in a template, and written as each platform
  spells it. A disc, a fixed row and a page that fills its window are arrangement, and were not
  expressible before.
- **Text alignment**, so a paragraph's lines sit centred or against an edge. The same `align` a
  stack gives its children, written on the text where each platform names it there.

### Added

- **A prop may have a default**, so a caller leaves out what it does not need: `var compact: Bool
  = false`, `compact: Boolean = false` and `withDefaults(defineProps<...>(), { compact: false })`
  all read as the same prop, and each platform writes the default the way it spells one. A flag
  with an obvious value no longer has to be named at every call site.

### Added

- **A fixed aspect ratio**, so a picture keeps the shape it was made for and nothing invents a crop
  of its own: `.aspectRatio`, `Modifier.aspectRatio` and `aspect-ratio`.

### Fixed

- **A prop whose type is a colour broke both natives.** The generated `SwiftUI` preview passed `0`
  where a colour was asked for, and the Compose file never imported `Color` unless something in the
  body happened to name one. A component cannot take a colour from its caller without both.

- **The SwiftPM check ran on Linux, where there is no SwiftUI to compile against.** Linux ships a
  Swift of its own, so the check was gated on the wrong thing: it is an Apple-platform check and
  now says so.
- **The install documentation described a Weft that has no release.** There is no archive, no npm
  package and no version to pin, so every path in it failed. Both the README and `docs/install.md`
  lead with building from source, and `tools/weft-sync` says the same rather than pointing at a
  command that would pin a version nothing can resolve.

- **The shell lint skipped itself on a machine without shellcheck** and still reported the gate as
  passed, so the same scripts went green locally and red on a runner that has it. A missing linter
  is now a failure with the line that installs it, and three findings it had been hiding are fixed:
  a markdown backtick read as a substitution, `ls` used to count files, and a program embedded in a
  quoted string, which is a file of its own now.
- **Four checks passed when the tool they drive was broken.** A tool that is absent cannot run,
  which is a skip; a tool that is present and fails is a failure.

- **The Gradle plugin ignored the root it was given.** `weft { root = ... }` was read for the task
  but not for finding `weft.config`, the binary or the output directory, each of which walked up
  from the module instead, so a project whose shared source sits beside the app rather than inside
  it could not be built at all. Its inputs are now the directories `weft.config` names, so a change
  to a component re-runs the task wherever the component is kept, and the generated output is no
  longer tracked as an input of the task that writes it.
- **The SwiftPM check compiled the support file with no image loader**, which the support file now
  calls.

- **The Vite plugin imported its installer without an extension**, which Vite warns about on every
  build that loads the plugin from source. The import names the file it means.

- **An opacity reached Kotlin without its suffix.** Compose takes a fraction as a `Float`, and a
  bare `0.75` there is a `Double`, so any component that faded anything failed to compile.

- **How big a component draws was passed to it as a prop.** A width, a height or an aspect ratio on
  an adapter was written as an argument, so the component had to know a layout decision that was
  never its own. Each platform now writes it as the modifier or style it is, which on the web Vue
  hands straight to the component's own root element.

- **A picture filled its box with a CSS value that does not exist.** `fit` came out of the Vue
  emitter as `object-fit: fill`, which a browser ignores: filling a box is `cover` there and
  fitting inside it is `contain`.
- **A name inside a bound attribute was escaped into entities.** A keyword was written with double
  quotes inside a double-quoted attribute, so `"fill"` reached the template as `&quot;fill&quot;`
  and the expression no longer parsed.

- **A picture on iOS bypassed the app's own loader.** The generated support file reached for
  `AsyncImage` directly, so every picture a shared component drew was fetched and decoded again
  outside the app's cache. It now calls `weftImageLoader`, as the Compose support already did.

- **A token inside an expression called a helper that does not exist.** Written in a condition
  rather than as a plain value, a colour came out of the Vue emitter as `token('color.fg')`. It is
  the same custom property it is anywhere else, so the browser reads the variable.

- **A value that is already text was drawn through a template.** A prop of type text came out as
  `Text("\(title)")` and `Text("$title")` rather than `Text(title)`, allocating a string on every
  draw to say what the value already said.

- **A stack sat differently on each platform.** With nothing said about its alignment, a column
  centred its children on `SwiftUI`, started them on Compose and stretched them on the web. Every
  stack now states the cross-axis centre the reference platform draws.
- **A component whose body is a conditional dropped the caller's modifier.** Each arm of a
  conditional at the root is the component's outermost element, so the modifier belongs on it.

- **`label:` was read as a component's children.** `Button(action:label:)` names the view it
  draws, so any component with a prop called `label` had the prop read as a slot and rejected.
  Only `Button` reads `label:` and `action:` that way now.
- **A `SwiftUI` button tinted whatever it drew.** The system style paints its content with the
  accent colour, so a card wrapped in a button came out blue. Weft draws a button's look from its
  own attributes, so every generated button is `.plain`.
- **A run of operators in a Swift source grouped wrongly.** The grammar nests a run to the right
  whatever the operators are, so `a == 1 && b == 2` was read as `a == (1 && (b == 2))` and written
  out that way to all three platforms. The reader now reads the whole run and rebuilds it by
  precedence. `!=` was not read at all, because the grammar hands it back as a custom operator.
- **Two independent `if`s merged into one chain**, in the `SwiftUI` and Compose readers, so a
  component where both conditions held drew only the first. An `else if` is nested inside its
  parent, so a sibling `if` starts a conditional of its own.

- A width class with no arm of its own drew nothing. All three emitters wrote one case per written
  arm, so a component with a `compact` and an `expanded` arm went blank at `medium`, and `SwiftUI`
  and Compose drew the larger arm there rather than the smaller one. Every class now belongs to
  the arm it inherits, in one grouped case, and `Responsive::groups` is where that rule lives.
- A width class inside a generated `v-if` was escaped as `&quot;`.
- The Compose emitter dropped `a11y-hint` entirely. A hint says what activating the element does,
  which `TalkBack` reads from the label on the click action, and that is what is written now.
- A corner radius inside a shape was read as the shape itself, because the search that found it
  matched the node it started from. `read-tree` grew `inner`, which looks below a node only.
- The Compose reader rejected `0.8`: the Kotlin grammar calls a fractional literal `float_literal`,
  which was not among the kinds it accepted. It also rejected a labelled length, `max = 320.dp`,
  and a derived value wrapped in `remember { … }`, which is how Compose spells one.
- A Vue component with an optional prop was written back out as `note?: string | undefined`, which
  reads as a union of types. The question mark says it once. The reader also now accepts
  `string | undefined`, which is the other way a person writes it.
- A whole number of density-independent units stays whole in Kotlin: `1.dp` was read as a
  fractional number where every other language read it as one.
- The generated Kotlin documented a composable with `///` rather than KDoc.
- Text that mixes words with a value was read as the value alone, so `Text("Hello \(name), welcome")`
  lost both halves of the sentence. Both native readers now read every part of a string in the
  order it was written, which is the ordinary way a person writes one.
- `weft audit` recognised nothing in a real codebase. A reader claims `.ui.swift`, and an
  application's own file is called `Card.swift`, so every file was counted as unreadable. The
  plain extension now decides when no reader claims the name outright.
- A block comment inside a view body was read as a view, so `/* … */` anywhere in a `SwiftUI` or
  Compose component was reported as outside the subset. A comment is a comment, wherever it is.
- The Gradle plugin declared a guessed output directory, `ui/src/main/kotlin/weft/generated`,
  whatever the project's `[output] android` said. Gradle decides whether the task is up to date
  from that, so a project that places its Kotlin anywhere else had a task that never settled.
- A picture's source read as a name from a fixed set, so `<Image name="star">` generated
  `WeftImage(name: .star)`, which is not Swift. A source is text, in every language.
- A `Column` that scrolls reads back as Weft's scrolling container rather than as a stack.

### Changed

- Crates are named for what they do, with no prefix: `diag`, `config`, `ir`, `tokens`,
  `read-vue`, `pass`, `plugin`, `emit`, `emit-swiftui`, `emit-compose`, `emit-vue`, `cli`. The
  repository is already called Weft, and the binary still is.
- `weft transfer` now writes the new source and removes the old one, rather than reporting the
  step a person would have to take by hand. One component still has exactly one source.
- A component's name comes from its file name up to the first dot, so an application's own
  `Card.swift` reads as `Card` just as `Card.ui.swift` does. That is what lets `weft import` read
  a file that was never named for Weft.
- The help on a loop with no key of its own no longer suggests Vue's spelling in a Kotlin file.
- A `v-for`'s names are in scope for everything the element carries, not only its list, so an
  accessibility label or a handler can read the item. Its `:key` belongs to the loop rather than
  riding along as an attribute, which is what the other two languages already did.
- `tools/verify-plugins.sh` builds the `SwiftPM` consumer package in release and prints what
  `swift build` said when it fails. A debug build compiles the generated previews, whose macro
  needs a plugin server a command-line `SwiftPM` has none of; the previews are already compiled
  against the iOS SDK by `tools/verify-ios.sh`.
- `unsafe_code` is denied rather than forbidden across the workspace, so the one crate that
  crosses the `WebAssembly` ABI can allow it with a reason. `tools/unsafe-check.sh` keeps that
  exception to exactly one crate and to zero blocks.
