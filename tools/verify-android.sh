#!/bin/sh
# Compiles the Compose Weft generated for the example project with kotlinc, against stand-ins for
# the slice of Compose it touches. It proves the generated Kotlin is well formed and well typed
# without an Android SDK or the Compose compiler plugin. Where kotlinc is absent it says so.
#
# A stand-in is written by the same hand as the emitter, so the two can agree with each other
# rather than with the platform: a signature guessed wrong passes here and fails the real build.
# Green here means well-formed Kotlin, never "compiles against Compose" — an emitter change is
# not done until a real Android build has read it.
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

# The regression baseline too, in its own compilation: it holds every component the conformance
# suite does, which is the whole of what this compiler can write. Pinning those bytes proves they
# do not drift; compiling them proves they were valid Kotlin in the first place. The support files
# are the same ones by another name, so the two cannot share a compilation.
cargo run --quiet --bin weft -- --root baseline build > /dev/null 2>&1
corpus="$(mktemp -d)"
trap 'rm -rf "$work" "$corpus"' EXIT
cp baseline/generated/android/*.kt "$corpus/"
cp tools/android-host/*.kt "$corpus/"
count=$(find "$corpus" -name '*.kt' | wc -l | tr -d ' ')
echo "verify-android: compiling $count files of the regression baseline"
kotlinc -nowarn -d "$corpus/out" "$corpus"/*.kt

echo "verify-android: and every component the conformance suite holds compiles"
