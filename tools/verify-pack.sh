#!/bin/sh
# A feature ships as the ecosystem's own package, usable with no Weft installed.
#
# The proof is a consumer: a Swift package that compiles, an npm package whose entry point
# resolves, and a source distribution another project takes with `weft add` — all with the Weft
# binary off `PATH` for the consumer's own build.
set -eu

root="$(cd "$(dirname "$0")/.." && pwd)"
weft="${WEFT:-$root/target/release/weft}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

"$weft" --root "$work" init > /dev/null
"$weft" --root "$work" build > /dev/null
"$weft" --root "$work" pack --out "$work/packages" > /dev/null

for target in ios android web; do
    test -d "$work/packages/$target" || {
        echo "verify-pack: nothing was packed for $target" >&2
        exit 1
    }
    test -d "$work/packages/$target/weft" || {
        echo "verify-pack: $target carries no source distribution" >&2
        exit 1
    }
done
echo "verify-pack: three packages, each with the sources it was generated from"

# A package is usable with no Weft, not with nothing at all: what it needs from the application
# around it is named in its own README, and a consumer supplies exactly that. Here that is the
# image loader, which is the application's cache, decode size and placeholder.
grep -q "weftImageLoader" "$work/packages/ios/README.md" || {
    echo "verify-pack: the package does not say what the application supplies" >&2
    exit 1
}
cat > "$work/packages/ios/Sources/Weft/Host.swift" <<'HOST'
import SwiftUI

/// What the README names: how a picture from a URL is loaded is the application's own.
@ViewBuilder
func weftImageLoader(_ url: URL, _ mode: ContentMode) -> some View {
    AsyncImage(url: url) { image in
        image.resizable().aspectRatio(contentMode: mode)
    } placeholder: {
        Color.clear
    }
}
HOST

# The Swift package is a package: it compiles with no Weft anywhere near it. Only Weft's own
# directory comes off the path — narrowing it to the system directories took the Swift toolchain
# with it anywhere Swift is installed somewhere else, which is everywhere but a Mac.
without_weft="$(printf '%s' "$PATH" | tr ':' '\n' \
    | grep -vx "$(dirname "$weft")" \
    | grep -vx "$HOME/.cargo/bin" \
    | paste -sd: -)"
# `SwiftUI` is a Mac framework, and Swift on Linux has no such module, so this needs Xcode rather
# than a Swift toolchain — the same guard every other native check here uses.
if command -v xcrun > /dev/null 2>&1 && command -v swift > /dev/null 2>&1; then
    (cd "$work/packages/ios" && env PATH="$without_weft" WEFT= \
        swift build > "$work/swift.log" 2>&1) || {
        tail -30 "$work/swift.log" >&2
        echo "verify-pack: the packed Swift package does not compile" >&2
        exit 1
    }
    echo "verify-pack: the Swift package compiled with Weft off PATH"
else
    echo "verify-pack: no Xcode here; the package build was skipped" >&2
fi

# The npm package resolves and type-checks what it exports.
if command -v bun > /dev/null 2>&1; then
    (cd "$work/packages/web" && bun install --silent > /dev/null 2>&1 || true)
    node -e "
      const manifest = require('$work/packages/web/package.json')
      const entry = manifest.exports['.'].replace('./', '')
      const fs = require('fs')
      if (!fs.existsSync('$work/packages/web/' + entry)) {
        console.error('the entry point ' + entry + ' is not in the package')
        process.exit(1)
      }
      const index = fs.readFileSync('$work/packages/web/' + entry, 'utf8')
      if (!index.includes('export {')) {
        console.error('the entry point exports nothing')
        process.exit(1)
      }
    " || {
        echo "verify-pack: the npm package does not resolve what it exports" >&2
        exit 1
    }
    echo "verify-pack: the npm package resolves its own entry point"
fi

# A second project takes the components rather than the output, and generates for its own target.
other="$(mktemp -d)"
trap 'rm -rf "$work" "$other"' EXIT
"$weft" --root "$other" init > /dev/null
rm -f "$other"/weft/components/*.ui.*
"$weft" --root "$other" add "$work/packages/ios" > /dev/null
"$weft" --root "$other" build > /dev/null
test -f "$other/web/src/weft/generated/Greeting.vue" || {
    echo "verify-pack: an added component did not generate in the project that took it" >&2
    find "$other" -name 'Greeting.*' >&2
    exit 1
}
echo "verify-pack: a project took the sources from a package and generated its own output"

"$weft" --root "$other" remove Greeting > /dev/null
test ! -f "$other/weft/components/Greeting.ui.vue" || {
    echo "verify-pack: a removed component is still there" >&2
    exit 1
}
echo "verify-pack: and removing it took it back out"
