#!/bin/sh
# Parses every workflow and checks each job names a runner and at least one step. A workflow that
# does not parse fails on the first push of a tag, which is the worst moment to find out.
set -eu
cd "$(dirname "$0")/.."

command -v bun > /dev/null 2>&1 || {
    echo "workflow-check: no bun; install one to run this check" >&2
    exit 0
}

exec bun "$(dirname "$0")/workflow-check.ts"
