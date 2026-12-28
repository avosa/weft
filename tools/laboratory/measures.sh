#!/bin/sh
# The laboratory still produces its numbers.
#
# A measurement that quietly stops working leaves a published number nobody can reproduce, which is
# what `docs/laboratory.md` exists to prevent. This runs each measurement and refuses one that
# produces nothing. It does not check the value — a number moving is the point of measuring — only
# that a number is still there to read.
set -eu
cd "$(dirname "$0")/../.."

command -v xcrun > /dev/null 2>&1 || {
    echo "laboratory: no xcrun, so the iOS measurement is skipped" >&2
    exit 0
}

out="$(sh tools/laboratory/ios-bytes.sh examples/chat 2>&1)" || {
    echo "laboratory: the iOS measurement failed" >&2
    echo "$out" | tail -5 >&2
    exit 1
}

for want in "source total" "module object"; do
    case $out in
        *"$want"*) ;;
        *)
            echo "laboratory: the iOS measurement no longer reports '$want'" >&2
            echo "help: docs/laboratory.md publishes it, so it has to stay measurable" >&2
            exit 1
            ;;
    esac
done

object="$(printf '%s\n' "$out" | sed -n 's/^module object *\([0-9][0-9]*\)$/\1/p')"
[ -n "$object" ] || {
    echo "laboratory: the compiled module reported no size" >&2
    exit 1
}
echo "laboratory: the generated module compiles and measures $object bytes"
