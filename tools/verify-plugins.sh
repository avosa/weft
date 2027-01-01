#!/bin/sh
# Proves each build plugin actually runs. The SwiftPM plugin is compiled and run by building a
# consumer package; the Vite plugin is type-checked against Vite's own types; the Gradle plugin is
# compiled where a Gradle is available. Each check says so and skips where its tool is absent.
set -eu

# A tool that is absent cannot run, and that is a skip. A tool that is present and fails is a
# failure: a check that passes when the thing it checks is broken is worse than no check.
cd "$(dirname "$0")/.."

if [ -x ".local/rust/current/bin/cargo" ]; then
    PATH="$(pwd)/.local/rust/current/bin:$PATH"
    export PATH
fi

root="$(pwd)"
cargo build --quiet --bin weft
weft="$root/target/debug/weft"

# Generated SwiftUI only compiles where SwiftUI exists, which is Apple's platforms. Linux ships a
# Swift of its own and no SwiftUI, so a Linux runner has a `swift` that cannot build this at all.
if [ "$(uname -s)" = Darwin ] && command -v swift > /dev/null 2>&1; then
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
    echo "verify-plugins: no SwiftUI on $(uname -s); the SwiftPM check was skipped" >&2
fi

if command -v bun > /dev/null 2>&1; then
    echo "verify-plugins: Vite"
    (cd plugins/vite && bun install --silent > /dev/null 2>&1 && bun run check)

    # Type-checking a plugin says nothing about whether a build runs it, so a real Vite build
    # runs it against a project and the generated Vue is read back.
    work="$(mktemp -d)"
    "$weft" --root "$work" init > /dev/null
    cat > "$work/package.json" <<'PACKAGE'
{
  "name": "weft-vite-check",
  "private": true,
  "type": "module"
}
PACKAGE
    cat > "$work/vite.config.ts" <<CONFIG
import { defineConfig } from 'vite'
import weft from '$root/plugins/vite/src/index.ts'

export default defineConfig({
  plugins: [weft({ build: true })],
  build: { write: false, rollupOptions: { input: 'main.ts' } },
})
CONFIG
    printf 'export const hello = 1\n' > "$work/main.ts"
    if (cd "$work" && bun add --silent vite > /dev/null 2>&1 \
        && WEFT="$weft" bunx vite build > /dev/null 2>&1); then
        placed="$(sed -n 's/^web *= *"\([^"]*\)".*/\1/p' "$work/weft.config" | head -1)"
        generated="$work/$placed/Greeting.vue"
        if [ -f "$generated" ] && grep -q "weft-vstack" "$generated"; then
            echo "verify-plugins: the Vite build generated Vue into $placed"
        else
            echo "verify-plugins: the Vite build wrote no Greeting.vue under $placed" >&2
            rm -rf "$work"
            exit 1
        fi
    else
        echo "verify-plugins: vite is installed and the build failed" >&2
        rm -rf "$work"
        exit 1
    fi

    # The dev server's watcher is the half a person works against, so it is driven too: the
    # source is changed and the generated file has to change with it.
    if (cd "$work" && WEFT="$weft" bun "$root/tools/vite-watch.ts" "$work" "$root"); then
        :
    else
        echo "verify-plugins: the Vite dev server did not regenerate on a change" >&2
        rm -rf "$work"
        exit 1
    fi
    rm -rf "$work"
else
    echo "verify-plugins: no bun; the Vite check was skipped" >&2
fi

if command -v gradle > /dev/null 2>&1; then
    echo "verify-plugins: Gradle"
    gradle_log="$(mktemp)"
    if (cd plugins/gradle && gradle --quiet build > "$gradle_log" 2>&1); then
        echo "verify-plugins: the Gradle plugin compiled"
    else
        # A gate that hides why it failed is a gate somebody has to run again by hand: the
        # build's own last words are the finding.
        echo "verify-plugins: gradle is installed and the plugin did not compile" >&2
        tail -n 40 "$gradle_log" >&2
        rm -f "$gradle_log"
        exit 1
    fi
    rm -f "$gradle_log"

    # Compiling a plugin says nothing about whether its task generates, so the task is run
    # against a project and the generated Kotlin is read back.
    work="$(mktemp -d)"
    "$weft" --root "$work" init --language compose > /dev/null
    cat > "$work/settings.gradle.kts" <<SETTINGS
rootProject.name = "weft-generate-check"

pluginManagement {
    includeBuild("$root/plugins/gradle")
    repositories {
        mavenCentral()
        gradlePluginPortal()
    }
}
SETTINGS
    printf 'plugins {\n    id("dev.weft")\n}\n' > "$work/build.gradle.kts"
    if (cd "$work" && WEFT="$weft" gradle --quiet weftGenerate > /dev/null 2>&1); then
        # Where the project says, not where the plugin guesses: the declared output decides
        # whether Gradle thinks the task is up to date.
        placed="$(sed -n 's/^android *= *"\([^"]*\)".*/\1/p' "$work/weft.config" | head -1)"
        generated="$work/$placed/Greeting.kt"
        if [ -f "$generated" ] && grep -q "fun Greeting" "$generated"; then
            echo "verify-plugins: the Gradle task generated Compose into $placed"
        else
            echo "verify-plugins: weftGenerate wrote no Greeting.kt under $placed" >&2
            rm -rf "$work"
            exit 1
        fi
        # A second run has nothing to do, which is what the declared inputs and output are for.
        again="$(cd "$work" && WEFT="$weft" gradle weftGenerate 2>&1 || true)"
        case "$again" in
          *"Task :weftGenerate UP-TO-DATE"*)
            echo "verify-plugins: and the second run had nothing to do"
            ;;
          *)
            echo "verify-plugins: weftGenerate ran again on an unchanged project" >&2
            rm -rf "$work"
            exit 1
            ;;
        esac
    else
        echo "verify-plugins: gradle is installed and weftGenerate failed" >&2
        rm -rf "$work"
        exit 1
    fi
    rm -rf "$work"
else
    echo "verify-plugins: no gradle; the Gradle check was skipped" >&2
fi
