#!/bin/sh
# What generated SwiftUI costs, compiled.
#
# Binary size is one of the axes the laboratory measures, and the one that needs no device: the
# same compiler an application's own build uses, at the optimisation a release ships at, over the
# whole generated module. The number is the module's, not each component's — under whole-module
# optimisation the compiler moves code between files, so a per-file object size is an artefact of
# where the source happened to sit rather than what a component costs. Source bytes are per
# component, because those are a fact about the file.
#
# Usage: ios-bytes.sh <project>
set -eu
cd "$(dirname "$0")/../.."

if [ -x ".local/rust/current/bin/cargo" ]; then
    PATH="$(pwd)/.local/rust/current/bin:$PATH"
    export PATH
fi

command -v xcrun > /dev/null 2>&1 || {
    echo "ios-bytes: no xcrun; this measurement needs a Mac with Xcode" >&2
    exit 0
}

project=${1:?name the project to measure}
sdk="$(xcrun --sdk iphonesimulator --show-sdk-path 2>/dev/null || true)"
[ -n "$sdk" ] || { echo "ios-bytes: no simulator sdk" >&2; exit 0; }

generated="$project/ios/Generated/Weft"
[ -d "$generated" ] || { echo "ios-bytes: no generated SwiftUI under $project" >&2; exit 1; }

min="$(sed -n 's/^ios_min *= *"\{0,1\}\([0-9.]*\).*/\1/p' "$project/weft.config" | head -1)"
target="arm64-apple-ios${min:-17.0}-simulator"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# The application's own models as a module, and the adapters it supplies, so an import and a call
# resolve here the way they do in the app.
if [ -d tools/ios-host/ChatModels ]; then
    mkdir -p "$work/modules"
    xcrun --sdk iphonesimulator swiftc -emit-module \
        -sdk "$sdk" -target "$target" -swift-version 6 \
        -module-name ChatModels -emit-module-path "$work/modules/ChatModels.swiftmodule" \
        tools/ios-host/ChatModels/*.swift 2> /dev/null || true
fi
mkdir -p "$work/src"
cp "$generated"/*.swift "$work/src/"
for host in tools/ios-host/*.swift; do
    [ -f "$host" ] && cp "$host" "$work/src/"
done

printf '%-32s %10s\n' "component" "source"
total=0
for file in "$generated"/*.swift; do
    name=$(basename "$file" .swift)
    bytes=$(wc -c < "$file" | tr -d ' ')
    printf '%-32s %10s\n' "$name" "$bytes"
    total=$((total + bytes))
done
printf '%-32s %10s\n' "source total" "$total"

echo
echo "compiling the module at release optimisation for $target"
if xcrun --sdk iphonesimulator swiftc -c -O -wmo \
    -sdk "$sdk" -target "$target" -swift-version 6 \
    -I "$work/modules" -module-name Measured \
    -o "$work/module.o" "$work/src"/*.swift > "$work/log" 2>&1; then
    printf '%-32s %10s\n' "module object" "$(wc -c < "$work/module.o" | tr -d ' ')"
else
    echo "ios-bytes: the module did not compile" >&2
    head -5 "$work/log" >&2
    exit 1
fi
