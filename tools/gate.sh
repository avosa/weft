#!/bin/sh
# The whole gate, in the order a failure is cheapest to read: formatting, lints, tests, build.
set -eu
cd "$(dirname "$0")/.."

run() {
    printf '\033[1;34m==>\033[0m %s\n' "$1"
    shift
    "$@"
}

run "formatting" cargo fmt --all -- --check
run "lints" cargo clippy --all-targets --all-features -- -D warnings
run "tests" cargo test --all-features
run "release build" cargo build --release
run "diagnostics table" sh tools/diagnostics.sh --check

printf '\033[1;32m==>\033[0m gate passed\n'
