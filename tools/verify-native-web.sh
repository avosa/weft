#!/bin/sh
# What a real browser makes of the tokens Weft wrote. The page is built from the project's own
# generated stylesheet, read back through a browser's computed styles, and held to what the
# design says — which is the first half of the gates a device answers for.
#
# Opt in: the browser driver is not installed by an ordinary build, and nothing here downloads
# one. Where none is installed this says so and stops with a word rather than passing quietly,
# because a check nobody ran is a check that failed.
set -eu
cd "$(dirname "$0")/.."

root="${1:-baseline}"
generated="${2:-generated/web}"
harness="tools/native-preview/web"

if ! command -v bun >/dev/null 2>&1; then
    echo "verify-native-web: no bun; install one to run this" >&2
    exit 2
fi
if [ ! -d "$harness/node_modules/playwright" ]; then
    echo "verify-native-web: no browser driver under $harness; link or install playwright there" >&2
    exit 2
fi

says="$(mktemp -t weft-expected)"
cargo run --quiet --bin weft -- --root "$root" report --expected "$says" >/dev/null
cd "$harness"
bun run probe.ts "../../../$root" "$generated" "$says"
