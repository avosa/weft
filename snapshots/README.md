# Snapshots

What Weft's output actually renders to, pinned.

`web/<Component>.<width>.html` is the generated Vue rendered at each of the five width classes,
by Vue's own server renderer, with the brand components stood in for by
`tools/snapshot-host/fixtures.ts`. A width class is a layout decision Weft makes, and a render is
what proves the decision reaches the page rather than only the source.

Run `sh tools/snapshot-web.sh` to check them and `sh tools/snapshot-web.sh --bless` to rewrite
them. The gate runs the check, so a change in layout shows up as a diff in a review.

Two things are deliberately not here. A theme is a set of CSS custom properties, so it changes
`weft-tokens.css` rather than any render, and that file is pinned by `weft build --check` along
with the rest of the generated source. iOS and Android render on a simulator or a device, which a
local gate cannot assume; their generated source is compiled by `swiftc` and `kotlinc` against the
real SDKs on every run, and their previews cover the same width classes for a person to look at.
