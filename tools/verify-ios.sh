#!/bin/sh
# Compiles the SwiftUI Weft generated for the example project against the real iOS SDK, with the
# previews included. This is the question Lynx failed: does the generated code actually build as
# ordinary native source? It needs a Mac with Xcode; elsewhere it says so and stops.
set -eu
cd "$(dirname "$0")/.."

if [ -x ".local/rust/current/bin/cargo" ]; then
    PATH="$(pwd)/.local/rust/current/bin:$PATH"
    export PATH
fi

command -v xcrun > /dev/null 2>&1 || {
    echo "verify-ios: no xcrun; this check needs a Mac with Xcode" >&2
    exit 0
}
sdk="$(xcrun --sdk iphonesimulator --show-sdk-path 2>/dev/null || true)"
[ -n "$sdk" ] || {
    echo "verify-ios: no iOS simulator SDK; install one through Xcode" >&2
    exit 0
}

project="examples/chat"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

cargo run --quiet --bin weft -- --root "$project" build > /dev/null
cp "$project"/ios/Generated/Weft/*.swift "$work/"
cp tools/ios-host/*.swift "$work/"

target="arm64-apple-ios$(sed -n 's/^ios_min *= *"\{0,1\}\([0-9.]*\).*/\1/p' "$project/weft.config" | head -1)-simulator"

# The app's model is a real module, because the generated code imports it by the name the project
# names in weft.config. An import that does not resolve is a build failure in an app, so it is one
# here too.
mkdir -p "$work/modules"
xcrun --sdk iphonesimulator swiftc -emit-module \
    -sdk "$sdk" -target "$target" -swift-version 6 \
    -module-name ChatModels -emit-module-path "$work/modules/ChatModels.swiftmodule" \
    tools/ios-host/ChatModels/*.swift

count="$(find "$work" -maxdepth 1 -name '*.swift' | wc -l | tr -d ' ')"
echo "verify-ios: typechecking $count files for $target"
xcrun --sdk iphonesimulator swiftc -typecheck \
    -sdk "$sdk" -target "$target" -swift-version 6 -D DEBUG \
    -I "$work/modules" \
    "$work"/*.swift

echo "verify-ios: the generated SwiftUI compiles, previews included"

# The regression baseline too, in its own typecheck: it holds every component the conformance
# suite does, which is the whole of what this compiler can write. Pinning those bytes proves they
# do not drift; typechecking them proves they were valid Swift in the first place.
cargo run --quiet --bin weft -- --root baseline build > /dev/null 2>&1
corpus="$(mktemp -d)"
trap 'rm -rf "$work" "$corpus"' EXIT
cp baseline/generated/ios/*.swift "$corpus/"
cp tools/ios-host/baseline/*.swift "$corpus/"
count="$(find "$corpus" -maxdepth 1 -name '*.swift' | wc -l | tr -d ' ')"
echo "verify-ios: typechecking $count files of the regression baseline"
xcrun --sdk iphonesimulator swiftc -typecheck \
    -sdk "$sdk" -target "$target" -swift-version 6 -D DEBUG \
    "$corpus"/*.swift

echo "verify-ios: and every component the conformance suite holds compiles"
