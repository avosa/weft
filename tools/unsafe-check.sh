#!/bin/sh
# Weft forbids unsafe everywhere except the one crate that crosses the WebAssembly ABI, and that
# crate needs the attribute rather than a block. This proves both: no unsafe block anywhere, and
# no allow of the lint outside crates/wasm.
set -eu
cd "$(dirname "$0")/.."

blocks=$(grep -rn --include='*.rs' -E '(^|[^A-Za-z_])unsafe[[:space:]]*\{' crates || true)
if [ -n "$blocks" ]; then
    echo "unsafe-check: an unsafe block is not allowed anywhere in Weft" >&2
    echo "$blocks" >&2
    exit 1
fi

allowed=$(grep -rln --include='*.rs' 'allow(\s*$\|allow($\|unsafe_code' crates | sort || true)
unexpected=$(printf '%s\n' "$allowed" | grep -v '^crates/wasm/' || true)
if [ -n "$unexpected" ]; then
    echo "unsafe-check: only crates/wasm may allow unsafe_code" >&2
    echo "$unexpected" >&2
    exit 1
fi

echo "unsafe-check: no unsafe block, and the lint is allowed only where the ABI needs it"
