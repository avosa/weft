# Authoring in Vue

A Weft component is a Vue single-file component with two blocks and nothing else: a
`<script setup lang="ts">` that declares what crosses the boundary, and a `<template>` of Weft
primitives. No `<style>` block: styling comes from tokens, because CSS has no meaning in
`SwiftUI` or Compose. A spacing, padding, radius, colour or duration names a token, never a number
or a hex value, so every target draws the same value; a width or a height may be a number, because
a fixed size is geometry.

```vue
<script setup lang="ts">
import type { Post } from '@app/models'
const props = defineProps<{ post: Post; lines?: number }>()
const emit = defineEmits<{ like: []; open: [id: string] }>()
const expanded = ref(false)
</script>

<template>
  <VStack :spacing="space.md" :padding="space.lg" :background="color.surface">
    <HStack :spacing="space.sm">
      <Text :type="type.headline">{{ post.author.name }}</Text>
      <Spacer />
      <Text :type="type.footnote">{{ post.timestamp }}</Text>
    </HStack>
    <Text :line-limit="expanded ? undefined : 3">{{ post.body }}</Text>
    <Button a11y-label="Like this post" @tap="emit('like')">
      <Text>Like</Text>
    </Button>
  </VStack>
</template>
```

## The script

| Written | Becomes |
| --- | --- |
| `defineProps<{ post: Post }>()` | A `let` on iOS, a parameter on Android, a prop on web |
| `defineEmits<{ like: [] }>()` | A closure, a lambda, an emit |
| `ref(false)` | `@State`, `remember { mutableStateOf(…) }`, `ref` |
| `computed(() => …)` | A computed property, a `remember`, a `computed` |
| `defineOptions({ fixedLayout: true })` | Confirms the component draws the same at every width |
| `import type { Post } from '…'` | The model type each platform imports |

A prop is text, a number, a boolean, a union of string literals, an imported model type, a list
of those, or a callback. Anything else cannot be written as a Swift `let`, a Kotlin parameter and
a Vue prop at once, and is reported by name.

Local state holds a scalar, because `@State`, `mutableStateOf` and `ref` all have to agree on its
type. Data loading, navigation and business logic stay in a native view model.

## The template

`a11y-order` says which element a screen reader meets first where that is not the order the
markup takes; higher is met first.

A `:curve="curve.brisk"` beside a `:motion` says which curve the change follows; without one it
eases in and out.

Primitives: `VStack`, `HStack`, `ZStack`, `Text`, `Image`, `Button`, `List`, `Grid`, `Spacer`,
`Scroll`, `Divider`, `Progress`, `Flow`. A `Flow` is a row whose children wrap at its edge, with
one `spacing` between them along both axes. A `Grid` takes a `columns` count and lays its children out in that
many equal columns. A `Divider` is drawn in its `foreground` or, without one, in
`color.separator`; a `Progress` is the waiting mark, twenty points across unless given a `width`
and `height`, drawn in its `foreground` or, without one, in `color.ink`. A token a fallback needs
has to exist, or the build stops (`E0408`). Anything else is a component you register as an adapter. A raw HTML tag is an error
that names the primitive to use instead.

Directives: `v-if`, `v-else-if`, `v-else`, `v-for`, `v-show`, `v-bind` with its `:` shorthand,
and `v-on` with its `@` shorthand. Nothing else has a native equivalent.

Accessibility: `a11y-label`, `a11y-hint`, `a11y-hidden`, `a11y-merge`, `a11y-heading`,
`a11y-selected`. A control
with no text of its own needs a label, and an image is either described or marked decorative. A
heading is what a reader lists and jumps between: `.accessibilityAddTraits(.isHeader)` on
`SwiftUI`, `heading()` in a semantics block on Compose, `role="heading"` on the web. The chosen
one of a set says so with `a11y-selected` bound to its state: `.accessibilityAddTraits(on ?
.isSelected : [])`, `selected = on`, and `aria-pressed` on a control or `aria-selected` elsewhere.

Widths: `width="fit"`, `"fill"`, `"max(600)"` or `"fixed(44)"`. A fixed width above 360 is an
error, because it stops adapting at exactly the point a tablet begins.

`"fillWhen(even)"` is a width said with a condition: the element fills its parent where the
condition holds and takes the width of what is inside it where it does not — a word in a row that
shares its width evenly, and the same word in a row that hugs its words. A condition between filling
and a *figure* is `E0507` instead: each platform spells "no cap" its own way, so the two shapes are
written as two branches.

`width-share` and `height-share` take a *fraction* of what the parent allows, where 1 is all of it:
a bar filled to the part of a story already watched, a column given a third of a row. A share is
not a scale — what is inside keeps its own size and is never stretched — and it is a fraction of the
**parent**, not of the screen. Compose and the browser each say that in one word; this toolchain
measures the parent on iOS and writes the frame from it, because `containerRelativeFrame` there
reads the nearest scroll view or window instead, which sizes a nested bar against the whole screen.

A fill written on the same element lands inside the share, so a colour or a gradient paints the
fraction rather than the width it was measured against.

## Drawing over something

`.overlay(alignment: .topTrailing) { … }` in Swift, `<Overlay align="topTrailing">` in Vue, and a
`Box(contentAlignment = …)` holding the thing and then the layer in Compose. All three say the same
thing: what is drawn over an element, **at the size that element ended up**.

That size is the whole point, and it is what separates an overlay from a stack. A stack takes the
size of the largest thing in it, so a mark put in one can make the thing under it grow. An overlay
cannot: a hairline follows the bubble's curve rather than deciding how big the bubble is, and a
badge sits on a tile's corner rather than widening the tile. Reach for a stack when the layers
decide the size together, and for an overlay when one of them already has.

A border is already an overlay — `weftBorder` draws one — so an edge needs no overlay of its own.

## Expressions

Literals, names, properties, indexing, arithmetic, comparison, logic, `??`, the conditional
operator, and ten calls: `count`, `isEmpty`, `trim`, `uppercase`, `lowercase`, `round`, `min`,
`max`, `clamp`, `text`.

That is the whole grammar, on purpose: every expression Weft accepts has to be writable in Swift
and Kotlin too. Anything larger moves to a native view model and arrives as a prop.

## Adapting to width

A value per class, mobile-first, where a class that is not written inherits the next smaller one:

```vue
<VStack :columns="{ compact: 1, medium: 2, expanded: 3 }">
```

A different structure per class:

```vue
<Adaptive>
  <template #compact><VStack><Text>stacked</Text></VStack></template>
  <template #expanded><HStack><Text>side by side</Text></HStack></template>
</Adaptive>
```

A class with no arm of its own draws the next smaller one, so the example above shows the stacked
arm on a phone and at `medium`, and the side-by-side arm from `expanded` up. Every class is
covered, on every platform: an unwritten class in the middle never draws nothing.

By default a component adapts to the space its parent gives it, not to the screen. `by-window` on
an `<Adaptive>` reads the whole window instead, which a very few components genuinely need. Each
platform is handed it by a second reader: the window scene on iOS, the configuration on Android,
and the window's own resize on the web.

The same two things written in the other two languages:

```swift
VStack(spacing: weftWidth.pick(compact: WeftSpace.sm, expanded: WeftSpace.lg)) {
  switch weftWidth {
  case .compact: Text("stacked")
  case .expanded: Text("side by side")
  }
}
```

```kotlin
Column(verticalArrangement = Arrangement.spacedBy(weftWidth.pick(compact = WeftSpace.sm, expanded = WeftSpace.lg))) {
    when (weftWidth) {
        WeftWidthClass.Compact -> { Text("stacked") }
        WeftWidthClass.Expanded -> { Text("side by side") }
    }
}
```

`weftWindowWidth` in place of `weftWidth` is what `by-window` is in Vue.

## Motion

A change that should be eased rather than jumped states how long it takes and what it watches:

```vue
<VStack :motion="duration.settle" :motion-value="open">
```

How long it takes can depend on something. The one thing it usually depends on is whether the
person asked for less movement, which every platform knows and Weft reads by name:

```vue
<VStack :motion="weftStillPreferred ? duration.quick : duration.settle" :motion-value="open">
```

Something that moves for as long as it is on screen — a loading sweep, a pulsing dot — is a value
going round, with the arrangement reading it. One turn takes the time it is given, and the value
travels from `0` to `1` and begins again:

```vue
<script setup lang="ts">
const phase = weftLoop(duration.settle)
</script>

<template>
  <VStack :opacity="0.4 + phase * 0.3" width="fill" :background="color.surface" />
</template>
```

A value that moves by itself goes one of three ways, and the name says which:

| | |
| --- | --- |
| `weftLoop(d)` | round and round, starting over — a sweep crossing a block |
| `weftSway(d)` | out and back, for as long as it is drawn — a dot breathing from full to faint |
| `weftOnce(d)` | once, as it arrives, and then still — a badge settling into place |

They are three different things to watch: fading out and snapping back reads as blinking rather
than breathing, and a pop that repeats is not a pop. So which one it is belongs to the component
rather than to the platform.

A beat that runs once can wait on something instead of on arriving. It then runs each time that
becomes true and at no other moment: not while it stays true, not when it goes false, and not on
arriving with it already true. A gauge that pops the moment a caption runs past its limit is
exactly this — arriving is not what happened, a reader typed one letter too many.

```vue
<script setup lang="ts">
const popped = weftOnce(duration.quick, { on: over })
</script>
```

```vue
<script setup lang="ts">
const breath = weftSway(duration.quick)
</script>
```

Each platform answers with its own — `repeatForever`, an endless transition, the page's own clock,
and for a value that goes once, an animation that settles at its end. A person who asked for less
movement is given the value at rest, so nothing on their screen moves, and no component has to ask.

## An edge drawn in dashes

A solid edge says a thing is there. An edge drawn in dashes says the shape of what is coming,
which is what an empty state is made of:

```vue
<VStack :border="color.border" :border-width="1" :border-dash="6" :radius="radius.lg">
```

How long each dash is rides with the colour, the way its width does. SwiftUI strokes it, the
browser sets a border style, and Compose — whose own edge is only ever solid — draws it, from one
helper Weft writes beside the components rather than into each of them.

## Sizing

How wide or how tall is usually a number, and sometimes something only known as the component
draws — a bar as tall as the level it shows, a block a caller sizes:

```vue
<VStack width="fixed(3)" height="given(tall)">
```

A number stays a number, because a fixed size is checked against a phone-only design and a size
worked out while drawing cannot be.

## Handlers

An event handler reports an event or changes local state, and nothing else:

```vue
@tap="emit('like')"
@tap="emit('open', post.id)"
@tap="expanded = !expanded"
```

`expanded = !expanded` reads back as a toggle, so every platform writes the idiomatic form.

## Adapters

An adapter says what a component name becomes on each platform, and whether it is **brand**
(identical everywhere, driven by tokens) or **platform** (the native control).

```toml
# weft/adapters/app.toml
[Avatar]
kind = "brand"
ios = "AppAvatar"
android = "AppAvatar"
web = "AppAvatar"

[Toggle]
kind = "platform"
ios = "Toggle"
android = "Switch"
web = "GSwitch"

[MapView]
kind = "extern"
```

An `extern` component is declared in Weft and written by hand on each platform. Weft generates
the Swift protocol, the Kotlin interface and the Vue prop types; your app implements them.

An adapter you write by hand takes a shared component's values straight, so on the web **a prop
that may be absent accepts `null` as well as being left off** — an api that says a thing is not
there says `null`, and Weft passes that through rather than converting it at every call. A prop
your adapter gives a default is never absent inside it, so that one stays a single type.

## Vue, Nuxt and everything else built on Vue

The Vue target writes plain Vue 3 single-file components with `<script setup lang="ts">`, and
nothing framework-specific: no router, no store, no app-level import. That is deliberate, and it
is what makes the output work unchanged in a plain Vite app, in Nuxt, in Quasar, in Ionic Vue, in
Storybook and under Vitest.

For Nuxt, point the output at the directory Nuxt already scans and its auto-import finds the
components with no further configuration:

```toml
[output]
web = "web/app/components/weft"
```

React and Svelte are not Vue, so each is its own target rather than a setting on this one, and
each is an emitter against the same IR.

## Moving a component in or out

`weft import App/Card.swift` reads a component an application already has and writes it as a Weft
source, and `weft import App/Components` does the whole directory: everything that reads cleanly is
imported, and what stopped the rest is counted by diagnostic, the way `weft audit` reports it. `--as vue` writes it in another language instead, and `--dry-run` prints it without
writing anything. Whatever is outside the Weft subset is reported by name, with the alternative
that would have worked.

`weft transfer Card --to compose` changes which language owns a component that is already Weft's:
it writes the new source and removes the old one, so one component always has exactly one source.

Both are safe by construction. The written source is read back and compared against what it came
from before anything is written, and anything the move would lose stops it. Two things the other
languages cannot express are worth knowing about: text that mixes literals with more than one
value, and a loop key that is not the item itself.

## What each language can express

All three languages read and write the same component. A prop of a fixed set of names is a union
of string literals in Vue, a nested `enum Size: String` in Swift and an `enum class Size` in
Kotlin, and Weft reads the cases from any of the three.

A prop of a fixed set of names crosses the boundary as the text of its case, which is how all three
platforms carry it, and Weft checks the cases: comparing one with a name it cannot hold is an error
rather than a comparison that is quietly always false.

One difference is the languages' own and cannot be closed: `TypeScript` has a single number type,
so a whole number is `number` in Vue and `Int` in Swift and Kotlin. A component authored in Vue
arrives on the natives with `Double`; author in Swift or Kotlin where a prop has to be whole.

It shows up where it matters rather than silently: `weft transfer` and `weft import` read back
what they write and refuse a move that would lose it.

## Using another component

A component may use any other component in the project, by name:

```vue
<ConversationRow :conversation="row" :unread="unread" @open="emit('open', row.id)" />
```

Its props are the attributes and its events are the handlers, which is the same shape a primitive
takes, and Weft holds the use to the contract: a prop that is not declared, a required prop that is
missing and a handler for an event the component does not report are each named with the ones that
do exist. Components that end up using each other in a circle are named too, before anything draws
forever. Each target writes the call its own way: a `SwiftUI` initialiser, a composable call, and a
Vue component imported from the file beside it. Nothing has to be registered: an adapter is for a
component the **app** writes, and this is one Weft writes.

## Models

A model type is the app's, and every platform names its own module for it. The project says all
three once:

```toml
[models]
ios = "ChatModels"
android = "com.chat.models"
web = "@chat/models"
```

Each emitter writes the import its target needs: a Swift module, a Kotlin type import, a
`TypeScript` type import. A component carries the type's name and nothing about where it lives.
