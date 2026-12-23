#!/bin/sh
# Compiles the Compose Weft generated for the example project with kotlinc, against stand-ins for
# the slice of Compose it touches. It proves the generated Kotlin is well formed and well typed
# without an Android SDK or the Compose compiler plugin. Where kotlinc is absent it says so.
set -eu
cd "$(dirname "$0")/.."

if [ -x ".local/rust/current/bin/cargo" ]; then
    PATH="$(pwd)/.local/rust/current/bin:$PATH"
    export PATH
fi

command -v kotlinc > /dev/null 2>&1 || {
    echo "verify-android: no kotlinc; install one to run this check" >&2
    exit 0
}

project="examples/chat"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

cargo run --quiet --bin weft -- --root "$project" build > /dev/null
cp "$project"/android/ui/src/main/kotlin/weft/generated/*.kt "$work/"
cp tools/android-host/*.kt "$work/"

count=$(find "$work" -name '*.kt' | wc -l | tr -d ' ')
echo "verify-android: compiling $count files"
kotlinc -nowarn -d "$work/out" "$work"/*.kt

echo "verify-android: the generated Compose compiles"
