#!/usr/bin/env bash
# Tests scripts/test-engine.sh with a stand-in for cargo, so nothing is built.
#
#   bash scripts/test-test-engine.sh
#
# Needs bash and python3. CI runs it (.github/workflows/check.yml).
set -uo pipefail
script=${SCRIPT:-$(cd "$(dirname "$0")" && pwd)/test-engine.sh}
tmp=$(mktemp -d) || exit 1
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/bin" "$tmp/target/debug/deps"

# Three crates and twelve test programs (two batches). What matches $BREAK fails.
cat >"$tmp/bin/cargo" <<'EOF'
#!/usr/bin/env bash
if [ "$1" = metadata ]; then
  exec python3 -c '
import json
crates = [("a", {}), ("b", {"test-support": []}), ("c", {})]
packages = [{"name": n, "features": f, "targets": []} for n, f in crates]
programs = [{"name": "t%02d" % i, "kind": ["test"]} for i in range(12)]
print(json.dumps({"packages": packages + [{"name": "engine", "features": {}, "targets": programs}]}))'
fi
echo "$*" >>"$CALLS"
if [[ -n "$BREAK" && "$*" == *"$BREAK"* ]]; then
  echo 'test some::thing ... FAILED'
  echo 'test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out'
  exit 101
fi
echo 'test result: ok. 5 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out'
EOF
chmod +x "$tmp/bin/cargo"
# A log that can't be written, as on a full disk: every file mktemp names is in a missing folder.
mkdir "$tmp/no-log" "$tmp/no-temp"
printf '#!/bin/sh\necho "%s/missing/log"\n' "$tmp" >"$tmp/no-log/mktemp"
printf '#!/bin/sh\nexit 1\n' >"$tmp/no-temp/mktemp"
chmod +x "$tmp/no-log/mktemp" "$tmp/no-temp/mktemp"

passed=0 failed=0
# check NAME STATUS RUNS TEXT BREAK PATHS ARGUMENTS...: the script ends with STATUS after RUNS cargo
# runs, and TEXT is in its summary or in the cargo commands.
check() {
  local name=$1 want=$2 runs=$3 text=$4 break=$5 paths=$6 status=0 ran
  shift 6
  : >"$tmp/calls"; : >"$tmp/summary"
  PATH=${paths:+$tmp/$paths:}$tmp/bin:$PATH BREAK=$break CALLS=$tmp/calls CARGO_TARGET_DIR=$tmp/target \
    GITHUB_STEP_SUMMARY=$tmp/summary bash "$script" "$@" >"$tmp/out" 2>&1 || status=$?
  ran=$(grep -c '' "$tmp/calls")
  if [ "$status" = "$want" ] && [ "$ran" = "$runs" ] &&
    { [ -z "$text" ] || cat "$tmp/summary" "$tmp/calls" | grep -qF -- "$text"; }; then
    passed=$((passed + 1)); echo "ok   $name"
  else
    failed=$((failed + 1)); echo "FAIL $name: status $status, $ran runs; wanted $want, $runs and \"$text\""
  fi
}

check 'all crates pass' 0 3 '| 15 | 0 | 3 |' '' '' crates
check 'a crate gets its test-support feature' 0 3 '-p b --features=test-support' '' '' crates
check 'a failed crate is named and the next ones run' 1 3 'cargo test -p a (status 101)' '-p a' '' crates
check 'a failed batch is named and the next one runs' 1 4 '--test=t09 (status 101)' '--test=t00' '' engine 1/1
check 'a failure counts without a log' 1 3 'cargo test -p a (status 101)' '-p a' no-log crates
check 'a log that cannot be written is a failure' 1 3 'the counts are incomplete' '' no-log crates
check 'no temporary file: nothing runs' 1 0 '' '' no-temp crates

echo "test-test-engine.sh: $passed passed, $failed failed"
[ "$failed" = 0 ]
