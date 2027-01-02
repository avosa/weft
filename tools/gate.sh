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
# What the baseline lets the platform decide must be nothing: no theme, dynamic colour, system
# appearance or browser default reaches a generated component.
run "generated styling is the tokens'" sh tools/verify-styling.sh
run "generated iOS compiles" sh tools/verify-ios.sh
run "generated Android compiles" sh tools/verify-android.sh
run "generated web compiles" sh tools/verify-web.sh
# The no-lock-in promise, as a thing that can fail: eject everything, delete Weft, and build the
# application with its own toolchain alone.
run "an ejected app builds without Weft" sh tools/verify-eject.sh
run "incremental equals clean" sh tools/verify-incremental.sh
run "one command integrates an app" sh tools/verify-integrate.sh

# A target Weft does not carry itself is a command a project declares. The proof is a target
# written in another language generating beside the three, with nothing recompiled.
run "an independent target works" sh tools/verify-extension.sh

# A capability is something the application does rather than something Weft draws. The proof is an
# implementation: the protocol Weft writes is satisfied by hand and the compiler checks it.
run "a capability is typed on every target" sh tools/verify-capability.sh

# Compiling is not agreeing. Every fault that has reached a real screen compiled on all three and
# then meant different things: a fill centred here and started there, a tappable answering on its
# glyphs here and over its box there. These hold the rule that a platform default never decides
# the layout — wherever the three disagree when nobody says, Weft says it.
run "the three targets agree" cargo test --quiet -p conformance --test agreed

# What the compiler costs is measured rather than asserted. The measurement itself is the check: a
# tool that stops producing a number is a claim nobody can check any more, which is the one thing
# `docs/laboratory.md` forbids.
run "the laboratory still measures" sh tools/laboratory/measures.sh

# A feature ships as the ecosystem's own package. The proof is a consumer: a Swift package that
# compiles with Weft off PATH, and a project that takes the sources and generates its own output.
run "a package is usable with no weft" sh tools/verify-pack.sh
run "width snapshots" sh tools/snapshot-web.sh
# Every component of the regression baseline, drawn by the development painter against the render
# pinned for it: a reader, a pass or an emitter that moves a pixel is a difference somebody blesses.
# Every moment a component has: held still, caught at four points of a turn, and each piece of
# its own state at the other value. What each control tells assistive technology is read back
# from every one of them, and a control nobody can name or nobody can hit fails here.
run "every moment says what it is" cargo run --quiet --bin weft -- --root baseline simulate --check
run "pinned renders" cargo run --quiet --bin weft -- --root baseline compare
# What a release can show for itself: every gate, where it stands and the evidence behind it. A
# gate waiting on a device says so here rather than being left out, because a gate nobody ran is
# a gate that failed.
run "the report reads" cargo run --quiet --bin weft -- --root baseline report \
    --out "$(mktemp "${TMPDIR:-/tmp}/weft-report.XXXXXX")"
run "build plugins run" sh tools/verify-plugins.sh
# Installing packages the release binary, so it rides with the release build rather than with
# the pre-commit hook.
if [ "$fast" -eq 0 ]; then
    run "installers install" sh tools/verify-install.sh
fi
run "the playground module answers" sh tools/verify-wasm.sh

printf '\033[1;32m==>\033[0m gate passed\n'
