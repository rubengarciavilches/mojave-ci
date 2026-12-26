#!/bin/sh
# Tests scripts/check-script-extender-manifest on made-up manifests and lock files: a pair that
# agrees passes, and each difference it is there for is refused with its reason.
#
#   sh scripts/test-check-script-extender-manifest.sh [--test-suite]
#
# Needs Python 3 and a POSIX shell; no cargo. CI runs it (.github/workflows/check.yml).
set -eu
script=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd -P)/check-script-extender-manifest
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
root=$tmp/repo
case ${1-} in
    '') folder=script-extender ;;
    --test-suite) folder=test-suite ;;
    *) exit 2 ;;
esac
own=$root/$folder
passed=0
failed=0

registry='source = "registry+https://github.com/rust-lang/crates.io-index"'
entry() { # NAME VERSION [CHECKSUM]: a lock file's package, from crates.io when it has a checksum
    printf '\n[[package]]\nname = "%s"\nversion = "%s"\n' "$1" "$2"
    [ $# = 2 ] || printf '%s\nchecksum = "%s"\n' "$registry" "$3"
}
good() {
    rm -rf -- "$root"
    mkdir -p -- "$own"
    { echo 'version = 4'; entry engine 0.1.0; entry hashbrown 0.15.5 aa; entry hashbrown 0.16.1 bb
        entry wgpu-hal 30.0.1; entry winit 0.30.0 cc; } >"$root/Cargo.lock"
    { echo 'version = 4'; entry engine 0.1.0; entry hashbrown 0.16.1 bb
        if [ "$folder" = script-extender ]; then
            entry iced-x86 1.22.0 dd; entry lazy_static 1.5.1 ee
        fi
        entry "$folder" 0.1.0; entry wgpu-hal 30.0.1; } >"$own/Cargo.lock"
    cat >"$root/Cargo.toml" <<'TOML'
[workspace]
members = ["viewer",
    "crates/engine"]

[patch.crates-io]
wgpu-hal = { path = "vendor/wgpu-hal" }

# The play build.
[profile.play]
inherits = "release" # as release
debug = 0

[profile.play.package.engine]
opt-level = 1
# One unit each.
codegen-units = 512

[profile.play-opt]
inherits = "release"

[profile.release.package.engine]
codegen-units = 1

[profile.dev.package.nvinspect]
opt-level = 1
TOML
    # The same settings in another order, with other spaces and comments; no dev profile.
    cat >"$own/Cargo.toml" <<'TOML'
[package]
name = "script-extender"

[workspace]

[profile.release.package.engine]
codegen-units=1 # one

[profile.play]
debug = 0
inherits = "release"

[profile.play.package.engine]
opt-level = 1
codegen-units = 512

[profile.play-opt]
inherits = "release"

[patch.crates-io]
wgpu-hal = { path = "../vendor/wgpu-hal" }
TOML
}
result() { # NAME, then the test's own command
    name=$1
    shift
    if "$@"; then
        passed=$((passed + 1))
        printf 'ok   %s\n' "$name"
    else
        failed=$((failed + 1))
        printf 'FAIL %s (status %s; %s)\n' "$name" "$status" "$(cat "$tmp/err")"
    fi
}
run() {
    status=0
    set -- "$root"
    if [ "$folder" = test-suite ]; then set -- --test-suite "$root"; fi
    python3 "$script" "$@" >"$tmp/out" 2>"$tmp/err" || status=$?
}
refused() { # NAME, TEXT the refusal must hold: exactly one line, and it names what differs
    run
    result "$1" sh -c '[ "$1" = 1 ] && [ "$(wc -l <"$2")" -eq 1 ] && grep -qF -e "$3" "$2"' x "$status" "$tmp/err" "$2"
    good
}
change() { # FILE, SED-SCRIPT: the edit must change the file
    sed -e "$2" "$1" >"$tmp/new"
    ! cmp -s "$1" "$tmp/new" || { echo "the test's edit changes nothing: $2" >&2; exit 1; }
    cp -- "$tmp/new" "$1"
}

good
run
result "manifests that agree pass, whatever their order, spaces and comments" [ "$status" = 0 ]

change "$own/Cargo.lock" 's/^version = "0.16.1"/version = "0.17.0"/'
refused "a shared package in another version" "hashbrown 0.17.0, and the root Cargo.lock has not the same one"
change "$own/Cargo.lock" 's/^checksum = "bb"/checksum = "aa"/'
refused "a shared package with another checksum" "hashbrown 0.16.1, and the root Cargo.lock has not the same one"
change "$own/Cargo.lock" "/^name = \"wgpu-hal\"/{n;s/\$/\\
$(printf '%s' "$registry" | sed 's,[/&],\\&,g')\\
checksum = \"ff\"/;}"
refused "the published wgpu-hal in place of the vendored one" "wgpu-hal 30.0.1, and the root Cargo.lock has not the same one"
if [ "$folder" = test-suite ]; then
    entry zerocopy 0.8.0 aa >>"$root/Cargo.lock"
    entry zerocopy 0.8.0 aa >>"$own/Cargo.lock"
    printf '\n[[patch.unused]]\nname = "wgpu-hal"\nversion = "30.0.1"\n' >>"$own/Cargo.lock"
    run
    result "the last package before an unused patch matches" [ "$status" = 0 ]
    change "$own/Cargo.lock" 's/^version = "0.8.0"/version = "0.8.1"/'
    refused "drift before an unused patch" "zerocopy 0.8.1, and the root Cargo.lock has not the same one"
    entry iced-x86 1.22.0 dd >>"$own/Cargo.lock"
    refused "script extender exceptions stay local" "iced-x86 1.22.0, which is not in the root Cargo.lock"
fi
entry other 1.0.0 ff >>"$own/Cargo.lock"
refused "a package from crates.io that is not allowed" "other 1.0.0, which is not in the root Cargo.lock"
printf '\n[[package]]\nname = "far"\nversion = "1.0.0"\nsource = "git+https://example.invalid/far#01"\n' >>"$own/Cargo.lock"
refused "a package from Git" "far 1.0.0, which is not in the root Cargo.lock"
change "$own/Cargo.toml" '/^\[profile.play-opt\]/,/^$/d'
refused "a profile that is missing" "has no [profile.play-opt]"
printf '%s\n' 'profile.play-opt.package.engine.opt-level = 0' >"$tmp/first"
cat "$tmp/first" "$own/Cargo.toml" >"$tmp/new" && cp -- "$tmp/new" "$own/Cargo.toml"
refused "its own build setting written another way" "$folder/Cargo.toml: profile.play-opt.package.engine.opt-level of [] is not in a section of its own"
printf '%s\n' '"profile".release.lto = "fat"' >"$tmp/first"
cat "$tmp/first" "$own/Cargo.toml" >"$tmp/new" && cp -- "$tmp/new" "$own/Cargo.toml"
refused "its own build setting written with a quoted name" "is not in a section of its own"
printf '\n[profile.play-opt.package.other]\nopt-level = 0\n' >>"$own/Cargo.toml"
refused "a build section the root does not have" "has [profile.play-opt.package.other], and the root Cargo.toml has not"
change "$own/Cargo.toml" '/^\[profile.play.package.engine\]/,/^$/d'
refused "a package's section that is missing" "has no [profile.play.package.engine]"
change "$own/Cargo.toml" 's/^codegen-units = 512/codegen-units = 16/'
refused "another value" "[profile.play.package.engine] differs from the root Cargo.toml's in codegen-units"
change "$own/Cargo.toml" 's/^debug = 0/&\
lto = true/'
refused "a setting the root does not have" "[profile.play] differs from the root Cargo.toml's in lto"
change "$own/Cargo.toml" 's/^codegen-units=1 .*//'
refused "a release setting that is missing" "[profile.release.package.engine] differs from the root Cargo.toml's in codegen-units"
change "$own/Cargo.toml" '/^wgpu-hal/d'
refused "the patch without its entry" "[patch.crates-io] differs from the root Cargo.toml's in wgpu-hal"
change "$own/Cargo.toml" 's,"../vendor,"vendor,'
refused "the patch with another path" "[patch.crates-io] differs from the root Cargo.toml's in wgpu-hal"
change "$root/Cargo.toml" 's/^\[workspace\]/profile.play.lto = true\
&/'
refused "a root setting written another way" "is not in a section of its own"
rm -f -- "$own/Cargo.lock"
refused "no lock file of its own" "$folder/Cargo.lock cannot be read"
: >"$own/Cargo.lock"
refused "an empty lock file" "$folder/Cargo.lock lists no package"

printf 'test-check-script-extender-manifest.sh: %s passed, %s failed\n' "$passed" "$failed"
[ "$failed" = 0 ]
