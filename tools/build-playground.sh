#!/bin/sh
# Builds the compiler as WebAssembly and puts it beside the playground page. The module is the
# same core the command line uses; the page reimplements nothing.
set -eu
cd "$(dirname "$0")/.."

if [ -x ".local/rust/current/bin/cargo" ]; then
    PATH="$(pwd)/.local/rust/current/bin:$PATH"
    export PATH
fi

target="wasm32-unknown-unknown"
if [ ! -d ".local/rust/current/lib/rustlib/$target" ] \
    && ! rustc --print target-list 2> /dev/null | grep -q "^$target$"; then
    echo "build-playground: no $target standard library; run sh tools/toolchain-sync" >&2
    exit 1
fi

cargo build --quiet --release --package wasm --target "$target"

module="target/$target/release/wasm.wasm"
[ -f "$module" ] || {
    echo "build-playground: $module was not produced" >&2
    exit 1
}

cp "$module" playground/weft.wasm
size=$(wc -c < playground/weft.wasm | tr -d ' ')
echo "build-playground: playground/weft.wasm is $((size / 1024)) KB"
echo "build-playground: serve it with  python3 -m http.server --directory playground 8080"
