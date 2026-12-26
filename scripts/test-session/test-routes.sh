#!/bin/sh
# Run from a checkout with the local verify-mci helper, or give its path as the argument.
# route-plan prints the steps, keys and capture frames without starting the game.
set -eu
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
verify=${1:-"$here/../../.claude/skills/verify-mci/mci-verify"}
if [ ! -x "$verify" ]; then
    echo "The mci-verify helper is missing or not executable. Pass its path from the local verify-mci skill." >&2
    exit 1
fi
unset MCI_COMMANDS
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
for name in menu load roundtrip reference commands; do
    "$verify" route-plan "$name" > "$tmp/plan"
    diff -u "$here/routes/$name.txt" "$tmp/plan"
    echo "$name route matches"
done
