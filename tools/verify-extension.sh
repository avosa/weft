#!/bin/sh
# An independent target works without modifying or recompiling the compiler.
#
# The extension is a Python script that has never been compiled against Weft. It is declared in a
# project's configuration, and the build generates for it beside the targets Weft carries itself.
set -eu

root="$(cd "$(dirname "$0")/.." && pwd)"
weft="${WEFT:-$root/target/release/weft}"
extension="$root/tools/extension-host/harmonyos.py"

if ! command -v python3 > /dev/null 2>&1; then
    echo "verify-extension: no python3 here; the extension check was skipped" >&2
    exit 0
fi

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
"$weft" --root "$work" init > /dev/null

# A target the compiler has never heard of, declared as a command. The target list is written
# across several lines, so it is rewritten whole rather than by line.
python3 - "$work" "$extension" <<'CONFIG'
import re
import sys

work, extension = sys.argv[1], sys.argv[2]
path = f"{work}/weft.config"
text = open(path).read()
text = re.sub(
    r"targets = \[[^\]]*\]",
    'targets = ["ios", "android", "web", "harmonyos"]',
    text,
    count=1,
)
text += f'\n[extensions.harmonyos]\ncommand = "{extension}"\n'
open(path, "w").write(text)
CONFIG

"$weft" --root "$work" build > "$work/build.log" 2>&1 || {
    cat "$work/build.log" >&2
    echo "verify-extension: the build refused a declared extension" >&2
    exit 1
}

placed="$(sed -n 's/^harmonyos *= *"\([^"]*\)".*/\1/p' "$work/weft.config" | head -1)"
placed="${placed:-generated/harmonyos}"
written="$work/$placed/Greeting.ets"
if [ ! -f "$written" ]; then
    echo "verify-extension: nothing was written to $placed" >&2
    find "$work" -name '*.ets' >&2
    exit 1
fi
grep -q "export struct Greeting" "$written" || {
    echo "verify-extension: what the extension wrote is not what it said" >&2
    cat "$written" >&2
    exit 1
}
test -f "$work/$placed/WeftTokens.ets" || {
    echo "verify-extension: the extension's support file is missing" >&2
    exit 1
}
echo "verify-extension: a target written in Python generated beside the three Weft carries"

# What `weft targets` says comes from the extension itself, not from a list in the compiler.
"$weft" --root "$work" targets 2>/dev/null | grep -q "harmonyos" || {
    echo "verify-extension: the extension is not listed among the targets" >&2
    exit 1
}
echo "verify-extension: and it is listed among the targets this project can write"

# An extension speaking another protocol says so rather than failing in the middle of a build.
cat > "$work/future.py" <<'FUTURE'
#!/usr/bin/env python3
import json, sys
json.load(sys.stdin)
json.dump({"protocol": 99, "target": "harmonyos", "file_extension": "ets"}, sys.stdout)
FUTURE
chmod +x "$work/future.py"
sed -i.bak "s|^command = .*|command = \"$work/future.py\"|" "$work/weft.config"
rm -f "$work/weft.config.bak"
if "$weft" --root "$work" build > "$work/future.log" 2>&1; then
    echo "verify-extension: a build accepted an extension from another protocol" >&2
    exit 1
fi
grep -q "protocol 99" "$work/future.log" || {
    echo "verify-extension: the protocol mismatch was not named" >&2
    cat "$work/future.log" >&2
    exit 1
}
echo "verify-extension: and one built for another release says so by name"
