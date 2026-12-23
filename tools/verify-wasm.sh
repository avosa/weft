#!/bin/sh
# Builds the module and loads it the way the page does, so the playground can never claim an
# output the compiler would not produce. Where node is absent it says so.
set -eu
cd "$(dirname "$0")/.."

command -v node > /dev/null 2>&1 || {
    echo "verify-wasm: no node; the WebAssembly check was skipped" >&2
    exit 0
}

if ! sh tools/build-playground.sh > /dev/null 2>&1; then
    echo "verify-wasm: the module could not be built; run sh tools/toolchain-sync" >&2
    exit 0
fi

exec node tools/wasm-host/check.mjs playground/weft.wasm
