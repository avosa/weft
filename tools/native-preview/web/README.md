# The browser a gate asks

What a real browser makes of what Weft wrote, read back off the page rather than off the
stylesheet: a custom property is a promise, and this is the browser keeping it.

`probe.ts <project root> <generated web directory> <what the design says>` builds one page from
the project's own generated token stylesheet — a swatch per colour, a line per text style — opens
it in a browser in both appearances, reads the computed styles back, and holds them to what
`weft report --expected` says the design decided. Every difference is a line naming the token,
the appearance, what the page drew and what the design says.

It is opt in. The browser driver is not installed by an ordinary build and nothing here downloads
one: link a `node_modules/playwright` into this directory, or install one. Where none is
installed `tools/verify-native-web.sh` says so and stops, because a check nobody ran is a check
that failed.
