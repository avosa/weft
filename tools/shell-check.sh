#!/bin/sh
# Every shell script in the repository, through the shell's own parser and through shellcheck, so
# a broken or sloppy script never reaches a hook.
set -eu
cd "$(dirname "$0")/.."

scripts="$(find tools nix .githooks -type f 2>/dev/null | sort)"
[ -n "$scripts" ] || { echo "shell-check: no scripts found"; exit 0; }

# A machine without shellcheck used to skip the lint and still say the gate passed, so the same
# scripts went green here and red on a machine that has it. A missing linter is a missing gate.
if ! command -v shellcheck > /dev/null 2>&1; then
    echo "shell-check: shellcheck is not installed, so this gate cannot run" >&2
    echo "shell-check: install it with \`brew install shellcheck\` or \`nix develop\`" >&2
    exit 1
fi

count=0
for script in $scripts; do
    head -1 "$script" | grep -q '^#!/bin/sh' || continue
    sh -n "$script"
    shellcheck -s sh "$script"
    count=$((count + 1))
done

echo "shell-check: $count scripts, parsed and linted"
