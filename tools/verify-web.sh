#!/bin/sh
# Compiles the Vue Weft generated for the example project with Vue's own single-file component
# compiler, and type-checks the result. It proves the generated Vue is well formed by the same
# parser a project's build uses, not by Weft's reading of it. Where bun is absent it says so.
set -eu
cd "$(dirname "$0")/.."

if [ -x ".local/rust/current/bin/cargo" ]; then
    PATH="$(pwd)/.local/rust/current/bin:$PATH"
    export PATH
fi

command -v bun > /dev/null 2>&1 || {
    echo "verify-web: no bun; install one to run this check" >&2
    exit 0
}

project="examples/chat"
cargo run --quiet --bin weft -- --root "$project" build > /dev/null

cd tools/web-host
bun install --silent > /dev/null 2>&1 || {
    echo "verify-web: bun install failed; skipping" >&2
    exit 0
}
exec bun run check
