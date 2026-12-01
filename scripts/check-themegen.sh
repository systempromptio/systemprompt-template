#!/usr/bin/env bash
# Gate G2: every file themegen writes matches a fresh generation byte for
# byte. Runs `themegen --check`, which names each file that differs or is
# missing and the first line where it parts.
#   scripts/check-themegen.sh              check the repository
#   scripts/check-themegen.sh --self-test  prove a hand edit fails and is named
#   scripts/check-themegen.sh --bin        build themegen and print its path
# Builds themegen once into extensions/ui/target (cargo honours
# CARGO_BUILD_JOBS). THEMEGEN_BIN names a built binary and skips the build.
# Without cargo the gate skips with a message, except under CI=true, where it
# fails. THEMEGEN_WEB_ROOT names where the web token files live; the default
# is themegen's own, storage/files/css.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
ui="$root/extensions/ui"

# Prints the binary's path; exit 3 means "cannot run here, skip".
themegen_bin() {
    if [ -n "${THEMEGEN_BIN:-}" ]; then
        echo "$THEMEGEN_BIN"
        return 0
    fi
    if ! command -v cargo > /dev/null 2>&1; then
        if [ "${CI:-}" = "true" ]; then
            echo "check-themegen: cargo is not installed and CI=true" >&2
            return 1
        fi
        echo "check-themegen: cargo is not installed; skipped (CI runs it)" >&2
        return 3
    fi
    # Why: lint-gates runs G2 and G9 at once and both build here; two cargo
    # runs that each install the pinned toolchain race in rustup, so the build
    # is taken one at a time, and a failed build fails the gate.
    local target="${CARGO_TARGET_DIR:-$ui/target}" lock="$ui/target/.themegen-build.lock" waited=0
    mkdir -p "$ui/target"
    until mkdir "$lock" 2> /dev/null; do
        sleep 1
        waited=$((waited + 1))
        if [ "$waited" -ge 900 ]; then
            echo "check-themegen: $lock has been held for 15 minutes; remove it if no build is running" >&2
            return 1
        fi
    done
    if ! (cd "$ui" && CARGO_TARGET_DIR="$target" cargo build --quiet --locked -p systemprompt-ui-themegen) >&2; then
        rmdir "$lock"
        echo "check-themegen: themegen did not build" >&2
        return 1
    fi
    rmdir "$lock"
    echo "$target/debug/systemprompt-ui-themegen"
}

check() {
    local bin status=0
    bin="$(themegen_bin)" || status=$?
    [ "$status" -eq 3 ] && return 0
    [ "$status" -eq 0 ] || return "$status"
    local web=()
    [ -z "${THEMEGEN_WEB_ROOT:-}" ] || web=(--web-root "$THEMEGEN_WEB_ROOT")
    "$bin" --check "${web[@]}"
}

self_test() {
    local bin status=0 tmp out pass=0 failn=0
    bin="$(themegen_bin)" || status=$?
    [ "$status" -eq 3 ] && return 0
    [ "$status" -eq 0 ] || return "$status"
    tmp="$(mktemp -d)"
    trap 'rm -rf "$tmp"' RETURN
    mkdir -p "$tmp/themes"
    for dir in "$ui"/themes/*/; do
        # themes/colour holds colour themes (ui-theme), not a brand: no theme.json.
        [ -f "$dir/theme.json" ] || continue
        mkdir -p "$tmp/themes/$(basename "$dir")"
        cp "$dir/theme.json" "$tmp/themes/$(basename "$dir")/"
    done
    cp "$ui/themes/theme.schema.json" "$tmp/themes/" 2> /dev/null || true
    run() { "$bin" --check --theme-dir "$tmp/themes" --out-root "$tmp/generated" 2>&1; }
    expect() {
        local name="$1" want="$2" needle="$3" code=0
        out="$(run)" || code=$?
        if [ "$code" -eq "$want" ] && { [ -z "$needle" ] || grep -qF -- "$needle" <<< "$out"; }; then
            pass=$((pass + 1))
        else
            failn=$((failn + 1))
            echo "check-themegen: self-test $name: exit $code, wanted $want naming '$needle'" >&2
            echo "$out" >&2
        fi
    }
    echo "check-themegen: self-test"
    expect "nothing generated" 1 "missing"
    "$bin" --theme-dir "$tmp/themes" --out-root "$tmp/generated" > /dev/null
    expect "fresh generation" 0 ""
    local file="$tmp/generated/web/core/variables.css" edited="$tmp/edited"
    awk 'NR == 6 { sub(/;$/, " ;") } { print }' "$file" > "$edited" && mv "$edited" "$file"
    expect "hand-edited value" 1 "variables.css: differs from regeneration at line 6"
    "$bin" --theme-dir "$tmp/themes" --out-root "$tmp/generated" > /dev/null
    sed '1d' "$tmp/generated/android/values/colors.xml" > "$edited" && mv "$edited" "$tmp/generated/android/values/colors.xml"
    expect "header removed" 1 "android/values/colors.xml: differs"
    echo "check-themegen: self-test $pass passed, $failn wrong"
    [ "$failn" -eq 0 ]
}

case "${1:-}" in
    '') check ;;
    --self-test) self_test ;;
    --bin) themegen_bin ;;
    *) echo "usage: scripts/check-themegen.sh [--self-test|--bin]" >&2; exit 2 ;;
esac
