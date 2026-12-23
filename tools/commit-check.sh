#!/bin/sh
# Reads a commit message and refuses what a reader would trip over.
set -eu
msg="${1:?usage: commit-check.sh <file>}"
[ -r "$msg" ] || { echo "commit-check: $msg cannot be read" >&2; exit 1; }

fail() {
    echo "commit-check: $1" >&2
    status=1
}
status=0

# The subject is the first line that is neither blank nor a comment.
subject="$(grep -v '^#' "$msg" | sed '/^[[:space:]]*$/d' | head -1)"
[ -n "$subject" ] || { echo "commit-check: the message is empty" >&2; exit 1; }

length="$(printf '%s' "$subject" | wc -c | tr -d ' ')"
[ "$length" -le 72 ] || fail "the subject is $length bytes; keep it to 72"

case "$subject" in
    *.) fail "the subject ends with a full stop" ;;
esac
case "$subject" in
    [A-Z]*) fail "the subject starts with a capital" ;;
esac

body="$(grep -v '^#' "$msg" | tail -n +2)"
if printf '%s\n' "$body" | awk 'length > 100 { print NR; found = 1 } END { exit !found }' \
    > /tmp/commit-check-long 2>/dev/null; then
    while read -r line; do
        echo "commit-check: body line $line runs past 100 characters" >&2
    done < /tmp/commit-check-long
    status=1
fi
rm -f /tmp/commit-check-long

# A dash this long is an em or en dash; rephrase the sentence instead.
if grep -q '[—–]' "$msg"; then
    fail "the message holds an em or en dash"
fi

# No tool or model attribution anywhere, and no process words.
for word in 'Co-authored-by' 'Generated with' 'Claude' 'Copilot' 'ChatGPT' 'AI-generated'; do
    if grep -qi "$word" "$msg"; then
        fail "the message names $word"
    fi
done

exit "$status"
