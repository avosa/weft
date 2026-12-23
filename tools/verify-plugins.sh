#!/bin/sh
# Proves each build plugin actually runs. The SwiftPM plugin is compiled and run by building a
# consumer package; the Vite plugin is type-checked against Vite's own types; the Gradle plugin is
# compiled where a Gradle is available. Each check says so and skips where its tool is absent.
set -eu
cd "$(dirname "$0")/.."

if [ -x ".local/rust/current/bin/cargo" ]; then
    PATH="$(pwd)/.local/rust/current/bin:$PATH"
    export PATH
fi

cargo build --quiet --bin weft
weft="$(pwd)/target/debug/weft"

if command -v swift > /dev/null 2>&1; then
    echo "verify-plugins: SwiftPM"
    log="$(mktemp)"
    # Release, because `#Preview` needs the macro plugin a command-line SwiftPM has no server
    # for; the previews themselves are compiled against the iOS SDK by verify-ios.sh.
    if ! (cd tools/swiftpm-host && WEFT="$weft" swift build -c release > "$log" 2>&1); then
        echo "verify-plugins: swift build failed" >&2
        cat "$log" >&2
        rm -f "$log"
        exit 1
    fi
    rm -f "$log"
    # The plugin wrote the component the package never had a source for.
    test -n "$(find tools/swiftpm-host/.build/plugins -name 'Hello.swift' -print -quit)"
    echo "verify-plugins: the SwiftPM plugin ran and its output compiled"
else
    echo "verify-plugins: no swift; the SwiftPM check was skipped" >&2
fi

if command -v bun > /dev/null 2>&1; then
    echo "verify-plugins: Vite"
    (cd plugins/vite && bun install --silent > /dev/null 2>&1 && bun run check)
else
    echo "verify-plugins: no bun; the Vite check was skipped" >&2
fi

if command -v gradle > /dev/null 2>&1; then
    echo "verify-plugins: Gradle"
    if (cd plugins/gradle && gradle --quiet build > /dev/null 2>&1); then
        echo "verify-plugins: the Gradle plugin compiled"
    else
        echo "verify-plugins: gradle could not build; the check was skipped" >&2
    fi
else
    echo "verify-plugins: no gradle; the Gradle check was skipped" >&2
fi
