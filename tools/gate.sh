#!/bin/sh
# The whole gate, in the order a failure is cheapest to read: formatting, lints, tests, build.
# With --fast, the release build is left out, which is what the pre-commit hook runs.
set -eu
cd "$(dirname "$0")/.."

# The project-local toolchain tools/toolchain-sync installs comes first, so the gate never lints
# with whatever happens to be on PATH.
if [ -x ".local/rust/current/bin/cargo" ]; then
    PATH="$(pwd)/.local/rust/current/bin:$PATH"
    export PATH
fi

command -v cargo > /dev/null 2>&1 || {
    echo "gate: no cargo on PATH; run sh tools/toolchain-sync, or sh nix/ensure.sh develop" >&2
    exit 1
}

pinned="$(tr -d ' \t\r\n' < .rust-version)"
found="$(cargo --version | cut -d' ' -f2)"
if [ "$pinned" != "$found" ]; then
    echo "gate: this is cargo $found and .rust-version pins $pinned" >&2
    echo "gate: run sh tools/toolchain-sync to install the pinned toolchain" >&2
    exit 1
fi

fast=0
[ "${1:-}" = "--fast" ] && fast=1

run() {
    printf '\033[1;34m==>\033[0m %s\n' "$1"
    shift
    "$@"
}

run "unsafe" sh tools/unsafe-check.sh
run "formatting" cargo fmt --all -- --check
run "lints" cargo clippy --all-targets --all-features -- -D warnings
run "tests" cargo test --all-features
if [ "$fast" -eq 0 ]; then
    run "release build" cargo build --release
fi
run "shell scripts" sh tools/shell-check.sh
run "workflows parse" sh tools/workflow-check.sh
run "diagnostics table" sh tools/diagnostics.sh --check
# The generated example is checked in, so a change in an emitter shows up as a diff a reviewer
# reads rather than as a surprise in somebody's app.
run "generated example" cargo run --quiet --bin weft -- --root examples/chat build --check
# The regression baseline: every component the conformance suite holds, generated for every
# target and pinned. A change in a reader, a pass or an emitter shows up here as a diff a
# reviewer reads rather than as a surprise in somebody's application.
run "regression baseline" cargo run --quiet --bin weft -- --root baseline build --check
run "generated iOS compiles" sh tools/verify-ios.sh
run "generated Android compiles" sh tools/verify-android.sh
run "generated web compiles" sh tools/verify-web.sh
# The no-lock-in promise, as a thing that can fail: eject everything, delete Weft, and build the
# application with its own toolchain alone.
run "an ejected app builds without Weft" sh tools/verify-eject.sh
run "incremental equals clean" sh tools/verify-incremental.sh
run "one command integrates an app" sh tools/verify-integrate.sh
run "width snapshots" sh tools/snapshot-web.sh
run "build plugins run" sh tools/verify-plugins.sh
# Installing packages the release binary, so it rides with the release build rather than with
# the pre-commit hook.
if [ "$fast" -eq 0 ]; then
    run "installers install" sh tools/verify-install.sh
fi
run "the playground module answers" sh tools/verify-wasm.sh

printf '\033[1;32m==>\033[0m gate passed\n'
