#!/usr/bin/env bash
# The tests of every crate in the workspace, split over CI's jobs (.github/workflows/engine-tests.yml).
#
#   scripts/test-engine.sh crates       every crate except `engine`
#   scripts/test-engine.sh engine 2/4   the second of four parts of crates/engine/tests; the first
#                                       part has the crate's unit and documentation tests too
#
# Each test program of `engine` holds the whole engine, and all of them at once fill a GitHub
# runner's disk. So they are built and run ten at a time, and DELETED from the target folder after
# each ten. A failure doesn't stop what comes after it: the script ends with status 1 once all has run.
# The counts go to the job's summary (GITHUB_STEP_SUMMARY), or to the screen without one.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 2

usage() { echo "usage: $0 crates | engine <part>/<parts>" >&2; exit 2; }
part=0 parts=0
case "${1-} ${2-}" in
  'crates ') what='Every crate except engine' ;;
  'engine '[1-9]/[1-9])
    part=${2%/*} parts=${2#*/} what="engine, part $2"
    [ "$part" -le "$parts" ] || usage ;;
  *) usage ;;
esac

deps=${CARGO_TARGET_DIR:-target}/debug/deps
log=$(mktemp) || exit 1
trap 'rm -f "$log"' EXIT
failed=()  # in the shell, so that a full disk can't hide a failure

# One `cargo test`: what it prints goes to the screen and to the log. An hour is over twice the
# slowest ten's time, so that a test that hangs doesn't take the later ones' turn.
run() {
  echo "::group::cargo test $*"
  timeout 60m cargo test --locked --no-fail-fast "$@" 2>&1 | tee -a "$log"
  local status=("${PIPESTATUS[@]}")
  echo "::endgroup::"
  [ "${status[0]}" = 0 ] || failed+=("cargo test $* (status ${status[0]})")
  [ "${status[1]}" = 0 ] || failed+=("cargo test $*: its log couldn't be written, so the counts are incomplete")
}

# The names cargo itself knows: the other crates, or the engine's test programs. A crate with a
# `test-support` feature gets it, as in a run of the whole workspace: some tests exist only with it.
names() {
  cargo metadata --locked --no-deps --format-version 1 | python3 -c '
import json, sys
packages = json.load(sys.stdin)["packages"]
if sys.argv[1] == "crates":
    names = [p["name"] + " --features=test-support" * ("test-support" in p["features"])
             for p in packages if p["name"] != "engine"]
else:
    names = [t["name"] for p in packages if p["name"] == "engine" for t in p["targets"] if "test" in t["kind"]]
print(*sorted(names), sep="\n")' "$1"
}
list=$(names "$1") && [ -n "$list" ] || { echo "cargo named nothing to test" >&2; exit 1; }
mapfile -t list <<<"$list"

if [ "$1" = crates ]; then
  for crate in "${list[@]}"; do
    run -p $crate  # unquoted: the name, then its feature if it has one
    find "$deps" -maxdepth 1 -type f -perm -u+x ! -name '*.so' -delete
  done
else
  if [ "$part" = 1 ]; then
    run -p engine --lib
    run -p engine --doc
  fi
  mine=()
  for i in "${!list[@]}"; do
    [ $((i % parts + 1)) != "$part" ] || mine+=("${list[i]}")
  done
  for ((i = 0; i < ${#mine[@]}; i += 10)); do
    ten=("${mine[@]:i:10}")
    run -p engine "${ten[@]/#/--test=}"
    for name in "${ten[@]}"; do rm -f "$deps/$name"-*; done
  done
fi

{
  echo "### $what"
  echo
  awk '/^test result: / { passed += $4; failed += $6; ignored += $8 }
    END { printf "| Passed | Failed | Ignored |\n| ---: | ---: | ---: |\n| %d | %d | %d |\n", passed, failed, ignored }' "$log"
  if [ ${#failed[@]} -gt 0 ]; then
    printf '\nThese ended with an error:\n\n```text\n'
    printf '%s\n' "${failed[@]}"
    grep -E '^test .* \.\.\. FAILED' "$log" | head -n 100
    printf '```\n'
  fi
} >>"${GITHUB_STEP_SUMMARY:-/dev/stdout}"
[ ${#failed[@]} = 0 ]
