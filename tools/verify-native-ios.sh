#!/bin/sh
# Whether SwiftUI lays a component out where the solver said it would. The programme is written
# from what the solver drew, compiled against the project's own generated source, and run.
#
# It needs a Mac with Xcode; elsewhere it says so and stops. Nothing here downloads anything.
set -eu
cd "$(dirname "$0")/.."

if [ -x ".local/rust/current/bin/cargo" ]; then
    PATH="$(pwd)/.local/rust/current/bin:$PATH"
    export PATH
fi

root="${1:-baseline}"
generated="${2:-generated/ios}"
allowed="${3:-tools/native-preview/ios/allowed}"

command -v xcrun > /dev/null 2>&1 || {
    echo "verify-native-ios: no xcrun; this check needs a Mac with Xcode" >&2
    exit 0
}

shape="$(mktemp "${TMPDIR:-/tmp}/weft-geometry.XXXXXX")"
stood="$(mktemp "${TMPDIR:-/tmp}/weft-fixtures.XXXXXX")"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

cargo run --quiet --bin weft -- --root "$root" report --geometry "$shape" > /dev/null
cargo run --quiet --bin weft -- --root "$root" report --fixtures "$stood" > /dev/null
python3 tools/native-preview/ios/write-main.py "$shape" "$stood" "$work/main.swift" "$root/$generated"
python3 tools/native-preview/ios/measure.py "$root/$generated" "$shape" "$work" "$allowed" "$root/adapters"
