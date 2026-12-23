#!/bin/sh
# Write docs/diagnostics.md from the registry, so the table is never out of date.
# With --check, fail instead of writing.
set -eu
cd "$(dirname "$0")/.."

cargo build --quiet --bin weft

out=$(mktemp)
{
    echo "# Diagnostics"
    echo
    echo "Every rule Weft enforces, with the code \`weft explain\` takes. This table is generated"
    echo "by \`tools/diagnostics.sh\`; edit the registry in \`crates/weft-diag/src/code.rs\`."
    echo
    echo "| Code | What it means |"
    echo "| --- | --- |"
    ./target/debug/weft explain --list | while read -r code title; do
        printf '| `%s` | %s |\n' "$code" "$title"
    done
} > "$out"

if [ "${1:-}" = "--check" ]; then
    if ! diff -u docs/diagnostics.md "$out" > /dev/null 2>&1; then
        echo "docs/diagnostics.md is out of date; run sh tools/diagnostics.sh" >&2
        diff -u docs/diagnostics.md "$out" >&2 || true
        rm -f "$out"
        exit 1
    fi
    rm -f "$out"
    echo "docs/diagnostics.md is current"
else
    mv "$out" docs/diagnostics.md
    echo "wrote docs/diagnostics.md"
fi
