# Adopting Weft in an application that already exists

Weft is not an all-or-nothing choice. A codebase is mostly not UI, most of its UI is not a
candidate, and the part that is comes across one component at a time. The first question is which
part — and `weft audit` answers it without changing a line.

## Point it at your clients

```sh
weft audit ios/Sources android/app web/src
```

Run with no directories, it looks in the places a client usually sits — `ios`, `android`, `web`,
`app`, `src`, `Sources`, `lib` — so a repository laid out the ordinary way needs no arguments.

What comes back, from a real application with three clients:

```
2855 files, 1151 of them views
  ios             351 views, 89 already Weft
  android         354 views, 89 already Weft
  web             446 views, 87 already Weft

     5  ready            arrangement over data, which Weft reads as it stands
   234  the platform's   holds a canvas, a gesture, a camera, a player or text entry
   176  to convert       the platform's own words, with nothing in the way
   471  not yet          a view Weft cannot read, with a reason below
   265  already Weft     written from a shared source
```

Four numbers, and each one is a decision:

- **ready** — Weft reads these as they stand. `weft import` takes them.
- **to convert** — views in the platform's own words with nothing in the way. This is the work, and
  it is the number a migration is measured against.
- **the platform's** — views holding something only a platform can draw. Leave them alone, and name
  them in `weft/adapters` where a shared component has to call one.
- **not yet** — views Weft cannot read, each with the reason. Some are a line to change; some are a
  feature Weft does not have, which is worth saying so.

## What is written more than once

```
156 written more than once, which is what one source puts right:
  ConversationRow        android ios web
  CommentRow             android ios web
  …
```

A name that is a view in more than one client is a second definition of one arrangement. That is a
bug with a delay on it: the next change lands in one of them and the clients drift apart silently.
This list is where the value of adopting Weft actually is, and it is the list that is hardest to
find by hand — the duplicates hide inside feature files, not in a components directory. In the
application above, `ConversationRow` was a private struct inside `ChatsView.swift`, a composable
inside `ChatsScreen.kt`, and a single-file component on the web. Nothing short of looking for it
finds it.

## What the platform keeps, and why

```
what the platform keeps
   154  text entry
    44  a player
    39  a canvas
    37  a gesture
     7  a camera
     2  a map
```

Weft owns arrangement; the platform keeps feel. A view with a text field, a video player, a drawn
canvas, a drag gesture, a camera or a map is one to keep writing by hand — and knowing that before
starting is worth more than discovering it halfway through a conversion.

An animation is deliberately not on that list. Weft carries motion, so a view that fades something
in is still arrangement.

## Then what

```sh
weft init                       # a weft.config, pointed at your clients
weft import ios/Sources/Shared  # every view in there that reads cleanly
weft check                      # every rule, writing nothing
weft build                      # into each client, as ordinary source
```

Nothing of Weft runs inside the application. Every file it writes is source the team's own build
compiles, and `weft eject` takes any of it back out permanently — see `docs/extending.md` for the
whole shape, and `weft project describe` for what a build would do.
