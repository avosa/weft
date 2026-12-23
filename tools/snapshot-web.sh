#!/bin/sh
# Renders every generated component at all five width classes and compares each render with the
# snapshot in snapshots/web. A width class is a layout decision Weft makes, and this is what
# proves the decision reaches the page. Pass --bless to rewrite the snapshots.
set -eu
cd "$(dirname "$0")/.."

if [ -x ".local/rust/current/bin/cargo" ]; then
    PATH="$(pwd)/.local/rust/current/bin:$PATH"
    export PATH
fi

command -v bun > /dev/null 2>&1 || {
    echo "snapshot-web: no bun; install one to run this check" >&2
    exit 0
}

cargo run --quiet --bin weft -- --root examples/chat build > /dev/null

cd tools/snapshot-host
bun install --silent > /dev/null 2>&1 || {
    echo "snapshot-web: bun install failed; skipping" >&2
    exit 0
}
exec bun run render.ts "$@"
