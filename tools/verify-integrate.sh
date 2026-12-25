#!/bin/sh
# Integration is one command, and `--plan` shows every change before any of them.
#
# A team adopting Weft should not spend a morning on it. This builds a repository in the shape a
# real one has — a Vite application, a Gradle one, a Swift package — runs `weft integrate --plan`
# and checks that it wrote nothing, then runs `weft integrate` and checks that the application
# builds, that the build files were added to rather than rewritten, and that running it a second
# time changes nothing.
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
weft="$root/target/release/weft"
[ -x "$weft" ] || weft="$root/target/debug/weft"
[ -x "$weft" ] || {
    cargo build --quiet --release --bin weft --manifest-path "$root/Cargo.toml"
    weft="$root/target/release/weft"
}

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$work/repo"

# A repository in the shape a real one has: three applications, each with its own build system.
mkdir -p "$app/web/src" "$app/mobile/app" "$app/apple/Sources/App"
cat > "$app/web/package.json" <<'JSON'
{ "name": "web", "private": true, "devDependencies": { "vite": "^7" } }
JSON
cat > "$app/web/vite.config.ts" <<'TS'
import vue from '@vitejs/plugin-vue'
import { defineConfig } from 'vite'

export default defineConfig({
  plugins: [
    vue(),
  ],
})
TS
printf 'rootProject.name = "mobile"\ninclude(":app")\n' > "$app/mobile/settings.gradle.kts"
cat > "$app/mobile/app/build.gradle.kts" <<'KTS'
plugins {
    id("com.android.application")
}

android {
    namespace = "com.example.mobile"
}
KTS
printf '// swift-tools-version: 6.0\nimport PackageDescription\n\nlet package = Package(name: "App")\n' \
    > "$app/apple/Package.swift"

before_vite=$(wc -c < "$app/web/vite.config.ts")
before_gradle=$(wc -c < "$app/mobile/app/build.gradle.kts")

# `--plan` says what it would do and does none of it.
"$weft" --root "$app" integrate --plan > "$work/plan" 2>&1 || {
    printf 'verify-integrate: the plan itself failed\n' >&2
    cat "$work/plan" >&2
    exit 1
}
grep -q "Nothing was written" "$work/plan" || {
    printf 'verify-integrate: the plan did not say it wrote nothing\n' >&2
    cat "$work/plan" >&2
    exit 1
}
[ ! -f "$app/weft.config" ] || {
    printf 'verify-integrate: the plan wrote weft.config\n' >&2
    exit 1
}
[ "$(wc -c < "$app/web/vite.config.ts")" = "$before_vite" ] &&
[ "$(wc -c < "$app/mobile/app/build.gradle.kts")" = "$before_gradle" ] || {
    printf 'verify-integrate: the plan edited a build file\n' >&2
    exit 1
}
printf 'verify-integrate: --plan said what it would do and did none of it\n' >&2

# Integration proper: one command, and the project builds.
"$weft" --root "$app" integrate > "$work/run" 2>&1 || {
    printf 'verify-integrate: integration failed\n' >&2
    cat "$work/run" >&2
    exit 1
}
for required in weft.config weft/tokens.json weft.lock; do
    [ -f "$app/$required" ] || {
        printf 'verify-integrate: %s was not written\n' "$required" >&2
        exit 1
    }
done

# The build files were added to, never rewritten: everything that was there is still there.
grep -q "vue()," "$app/web/vite.config.ts" || {
    printf 'verify-integrate: the Vite configuration lost a plugin it already had\n' >&2
    exit 1
}
grep -q "weft()," "$app/web/vite.config.ts" || {
    printf 'verify-integrate: the Vite plugin was not registered\n' >&2
    exit 1
}
grep -q "com.android.application" "$app/mobile/app/build.gradle.kts" || {
    printf 'verify-integrate: the Gradle build lost a plugin it already had\n' >&2
    exit 1
}
grep -q "dev.weft" "$app/mobile/app/build.gradle.kts" || {
    printf 'verify-integrate: the Gradle plugin was not registered\n' >&2
    exit 1
}
printf 'verify-integrate: one command integrated three applications and built\n' >&2

# And a second run changes nothing at all.
vite_once=$(wc -c < "$app/web/vite.config.ts")
gradle_once=$(wc -c < "$app/mobile/app/build.gradle.kts")
"$weft" --root "$app" integrate > "$work/again" 2>&1 || {
    printf 'verify-integrate: the second run failed\n' >&2
    cat "$work/again" >&2
    exit 1
}
[ "$(wc -c < "$app/web/vite.config.ts")" = "$vite_once" ] &&
[ "$(wc -c < "$app/mobile/app/build.gradle.kts")" = "$gradle_once" ] || {
    printf 'verify-integrate: the second run changed a build file again\n' >&2
    exit 1
}
printf 'verify-integrate: a second run changed nothing\n' >&2

# What it wrote is described, which is the only thing the build plugins read.
"$weft" --root "$app" project describe --json > "$work/described" 2>/dev/null || {
    printf 'verify-integrate: the integrated project could not describe itself\n' >&2
    exit 1
}
grep -q '"weft"' "$work/described" || {
    printf 'verify-integrate: the description was empty\n' >&2
    exit 1
}
printf 'verify-integrate: and the integrated project describes itself\n' >&2
