#!/bin/sh
# Every shell script in the repository, through shellcheck when it is available and through the
# shell's own parser when it is not, so a broken script never reaches a hook.
set -eu
cd "$(dirname "$0")/.."

scripts="$(find tools nix .githooks -type f 2>/dev/null | sort)"
[ -n "$scripts" ] || { echo "shell-check: no scripts found"; exit 0; }

count=0
for script in $scripts; do
    head -1 "$script" | grep -q '^#!/bin/sh' || continue
    sh -n "$script"
    if command -v shellcheck > /dev/null 2>&1; then
        shellcheck -s sh "$script"
    fi
    count=$((count + 1))
done

if command -v shellcheck > /dev/null 2>&1; then
    echo "shell-check: $count scripts, parsed and linted"
else
    echo "shell-check: $count scripts parsed; shellcheck is not installed, so lints were skipped"
fi
