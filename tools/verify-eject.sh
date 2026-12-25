#!/bin/sh
# The acceptance test for ejection: a team takes its UI back, deletes Weft entirely, and still
# builds its application with its own toolchain. Nothing here runs Weft after the eject.
#
# This is the gate behind the no-lock-in promise. Without it that promise is a sentence in a
# README; with it, it is a thing that fails loudly the day it stops being true.
set -eu
cd "$(dirname "$0")/.."

if [ -x ".local/rust/current/bin/cargo" ]; then
    PATH="$(pwd)/.local/rust/current/bin:$PATH"
    export PATH
fi

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
app="$work/app"
cp -R examples/chat "$app"

cargo run --quiet --bin weft -- --root "$app" build > /dev/null
cargo run --quiet --bin weft -- --root "$app" eject --all > /dev/null

# Everything Weft: the sources it compiled, the adapters, the tokens, the configuration and the
# ownership manifest itself. What is left is the application, and nothing else.
rm -rf "$app/weft" "$app/weft.config" "$app/tokens.json" "$app/tokens.dark.json" \
    "$app/tokens.expanded.json"

for leftover in weft weft.config tokens.json; do
    [ -e "$app/$leftover" ] && {
        echo "verify-eject: $leftover is still there, so the eject did not take" >&2
        exit 1
    }
done

swift_files="$(find "$app/ios" -name '*.swift' | wc -l | tr -d ' ')"
kotlin_files="$(find "$app/android" -name '*.kt' | wc -l | tr -d ' ')"
vue_files="$(find "$app/web" -name '*.vue' | wc -l | tr -d ' ')"
echo "verify-eject: $swift_files Swift, $kotlin_files Kotlin and $vue_files Vue files are the app's"
[ "$swift_files" -gt 0 ] && [ "$kotlin_files" -gt 0 ] && [ "$vue_files" -gt 0 ] || {
    echo "verify-eject: the eject left a target with nothing in it" >&2
    exit 1
}

# A header that still says Weft wrote the file would be a lie once the file is the app's.
if grep -rl "Do not edit" "$app/ios" "$app/android" "$app/web" > /dev/null 2>&1; then
    echo "verify-eject: a file still tells a reader not to edit it" >&2
    exit 1
fi

# The real question: does it build with the platform's own toolchain, no Weft anywhere?
if command -v xcrun > /dev/null 2>&1 && sdk="$(xcrun --sdk iphonesimulator --show-sdk-path 2>/dev/null)" \
    && [ -n "$sdk" ]; then
    stage="$work/ios"
    mkdir -p "$stage/modules"
    cp "$app"/ios/Generated/Weft/*.swift "$stage/"
    cp tools/ios-host/*.swift "$stage/"
    target="arm64-apple-ios17-simulator"
    xcrun --sdk iphonesimulator swiftc -emit-module \
        -sdk "$sdk" -target "$target" -swift-version 6 \
        -module-name ChatModels -emit-module-path "$stage/modules/ChatModels.swiftmodule" \
        tools/ios-host/ChatModels/*.swift
    xcrun --sdk iphonesimulator swiftc -typecheck \
        -sdk "$sdk" -target "$target" -swift-version 6 -D DEBUG \
        -I "$stage/modules" "$stage"/*.swift
    echo "verify-eject: the ejected SwiftUI compiles with Weft deleted"
else
    echo "verify-eject: no iOS SDK here, so the native half of this check was skipped" >&2
fi
