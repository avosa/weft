#!/bin/sh
# Proves the three installers actually install. A release is packaged from the binary this
# checkout builds, into a directory that stands in for the published release, and each installer
# is run against it: the shell one, the one the Vite package ships, and the Gradle task. Each
# check says so and skips where its tool is absent.
#
# A digest mismatch has to stop an install, so that is checked too: an installer that fetches
# without verifying is worse than none.
set -eu
cd "$(dirname "$0")/.."
root="$(pwd)"

if [ -x ".local/rust/current/bin/cargo" ]; then
    PATH="$root/.local/rust/current/bin:$PATH"
    export PATH
fi

cargo build --quiet --release --bin weft
binary="$root/target/release/weft"
version="$("$binary" --version | cut -d' ' -f2)"

case "$(uname -m)" in
  arm64|aarch64) arch=aarch64 ;;
  x86_64|amd64) arch=x86_64 ;;
  *) echo "verify-install: unsupported architecture $(uname -m)" >&2; exit 0 ;;
esac
case "$(uname -s)" in
  Darwin) vendor=apple-darwin ;;
  Linux)
    if (ldd --version 2>&1 || true) | grep -qi musl; then
        vendor=unknown-linux-musl
    else
        vendor=unknown-linux-gnu
    fi
    ;;
  *) echo "verify-install: unsupported host $(uname -s)" >&2; exit 0 ;;
esac
triple="$arch-$vendor"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
release="$work/release"
name="weft-$version-$triple"

mkdir -p "$release" "$work/stage/bin"
cp "$binary" "$work/stage/bin/weft"
(cd "$work/stage" && tar -czf "$release/$name.tar.gz" bin)
cp tools/weft-sync "$release/weft-sync"
if command -v shasum > /dev/null 2>&1; then
    shasum -a 256 "$release/$name.tar.gz" | cut -d' ' -f1 > "$release/$name.tar.gz.sha256"
else
    sha256sum "$release/$name.tar.gz" | cut -d' ' -f1 > "$release/$name.tar.gz.sha256"
fi

# A project that pins this release, with nothing else in it.
project() {
    rm -rf "$work/project"
    mkdir -p "$work/project"
    printf '[project]\nname = "verify"\ntargets = ["ios", "web"]\n' > "$work/project/weft.config"
    printf 'weft = "%s"\nir = 1\nconfig_digest = "x"\n' "$version" > "$work/project/weft.lock"
    if [ -n "${1:-}" ]; then
        printf '\n[binaries]\n%s = "%s"\n' "$triple" "$1" >> "$work/project/weft.lock"
    fi
}

installed() {
    [ -x "$work/project/.local/weft/current/bin/weft" ] \
        && [ "$("$work/project/.local/weft/current/bin/weft" --version | cut -d' ' -f2)" = "$version" ]
}

echo "verify-install: the shell installer"
project ""
(cd "$work/project" && WEFT_RELEASE_BASE="file://$release" sh "$root/tools/weft-sync" > /dev/null)
installed || { echo "verify-install: weft-sync installed nothing runnable" >&2; exit 1; }

project "0000000000000000000000000000000000000000000000000000000000000000"
if (cd "$work/project" && WEFT_RELEASE_BASE="file://$release" sh "$root/tools/weft-sync" \
    > /dev/null 2>&1); then
    echo "verify-install: weft-sync installed a binary whose digest did not match" >&2
    exit 1
fi
echo "verify-install: it installs what the lock pins and refuses what it does not"

if command -v bun > /dev/null 2>&1; then
    echo "verify-install: the Vite package's installer"
    project ""
    (cd "$work/project" && WEFT_RELEASE_BASE="file://$release" \
        bun "$root/plugins/vite/src/bin.ts" . > /dev/null)
    installed || { echo "verify-install: the Vite installer installed nothing" >&2; exit 1; }

    project "00"
    if (cd "$work/project" && WEFT_RELEASE_BASE="file://$release" \
        bun "$root/plugins/vite/src/bin.ts" . > /dev/null 2>&1); then
        echo "verify-install: the Vite installer ignored a digest that did not match" >&2
        exit 1
    fi
    echo "verify-install: it installs what the lock pins and refuses what it does not"
else
    echo "verify-install: no bun; the Vite installer was not run" >&2
fi

if command -v gradle > /dev/null 2>&1; then
    echo "verify-install: the Gradle task"
    project ""
    cat > "$work/project/settings.gradle.kts" <<SETTINGS
rootProject.name = "weft-install-check"

pluginManagement {
    includeBuild("$root/plugins/gradle")
    repositories {
        mavenCentral()
        gradlePluginPortal()
    }
}
SETTINGS
    cat > "$work/project/build.gradle.kts" <<BUILD
plugins {
    id("dev.weft")
}

weft {
    releaseBase.set("file://$release")
}
BUILD
    if (cd "$work/project" && gradle --quiet weftInstall > /dev/null 2>&1); then
        installed || { echo "verify-install: weftInstall installed nothing runnable" >&2; exit 1; }
        echo "verify-install: it installs what the lock pins"
    else
        echo "verify-install: gradle is installed and the task failed" >&2
        exit 1
    fi
else
    echo "verify-install: no gradle; the Gradle task was not run" >&2
fi
