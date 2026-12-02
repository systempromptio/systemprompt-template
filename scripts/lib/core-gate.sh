#!/usr/bin/env bash
# Runs one of systemprompt-core's source gates over this repository from the
# sibling checkout (../systemprompt-core), so the rule and its scanner are
# core's, never a copy here that drifts from it.
#
#   scripts/lib/core-gate.sh GATE           over the roots scripts/core-gates.txt names
#   scripts/lib/core-gate.sh GATE ROOT...   over other roots, relative to GATE_ROOT
#   scripts/lib/core-gate.sh --list         the gates of the table
#   scripts/lib/core-gate.sh --self-test
#
# Allowlists are per package: <package>/gates/<name>.allow, the leading path
# relative to the package (scripts/lib/gate.sh). A gate core gives an
# allowlist (`core:<name>` in the table) reads them itself, rebased onto this
# root, and judges staleness itself. For a `filter` gate the runner drops the
# hits in a listed file or directory (`dir/`) and fails on an entry no hit
# uses, so the list only shrinks.
#
# Mode `shim` runs a core gate that knows only core's own tree: its script is
# copied beside a gate-scope.sh that lists this repository's roots (production
# files only: no `tests` or `target` directory), so the rule is still core's
# text at the checked-out rev.
#
# Locally a missing sibling skips the gate with a message (`just
# core-checkout` clones it) and a sibling off bridge/CORE_REF is a warning.
# In CI (CI set) both fail: gates.yml checks core out at CORE_REF.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/gate.sh"
TEMPLATE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TABLE="$TEMPLATE_ROOT/scripts/core-gates.txt"
CORE="${CORE_DIR:-$TEMPLATE_ROOT/../systemprompt-core}"

row() {
    awk -v g="$1" '!/^[[:space:]]*(#|$)/ && $1 == g' "$TABLE"
}

core_present() {
    local name="$1" ref head
    if [ ! -f "$CORE/scripts/lib/gate-scope.sh" ]; then
        if [ -n "${CI:-}" ]; then
            echo "$name: no sibling core at $CORE (CI must run .github/actions/core-checkout first)" >&2
            exit 1
        fi
        echo "$name: SKIPPED - no sibling core checkout at ../systemprompt-core (run: just core-checkout)"
        exit 0
    fi
    ref="$(tr -d '[:space:]' < "$TEMPLATE_ROOT/bridge/CORE_REF")"
    head="$(git -C "$CORE" rev-parse HEAD 2>/dev/null || echo unknown)"
    if [ "$head" != "$ref" ]; then
        if [ -n "${CI:-}" ]; then
            echo "$name: sibling core is at $head, bridge/CORE_REF names $ref" >&2
            exit 1
        fi
        echo "$name: note: sibling core is at ${head:0:9}, bridge/CORE_REF names ${ref:0:9}" >&2
    fi
}

run_gate() {
    local gate="$1" spec allow mode script status=0 out allowfile name
    shift
    spec="$(row "$gate")"
    [ -n "$spec" ] || { echo "core-gate: $gate is not in scripts/core-gates.txt" >&2; exit 2; }
    read -r _ allow mode _ <<<"$spec"
    cd "$GATE_ROOT" || exit 2
    if [ "$#" -eq 0 ]; then
        # shellcheck disable=SC2086
        set -- $(printf '%s\n' "$spec" | awk '{ for (i = 4; i <= NF; i++) print $i }')
    fi
    script="$CORE/scripts/$gate.sh"
    [ -f "$script" ] || { echo "core-gate: core has no scripts/$gate.sh" >&2; exit 2; }
    core_present "$gate"
    gate_tmp
    local -a roots=()
    local r
    for r in "$@"; do [ -e "$r" ] && roots+=("$r"); done
    [ "${#roots[@]}" -gt 0 ] || { echo "$gate: OK (no roots present)"; exit 0; }
    local -a flags=()
    allowfile="$GATE_TMP/allow"
    : > "$allowfile"
    case "$allow" in
        core:*) gate_allow "${allow#core:}" > "$allowfile" || exit 2; flags=(--allowlist "$allowfile") ;;
        filter) gate_allow "$gate" > "$allowfile" || exit 2 ;;
        -) ;;
        *) echo "core-gate: $gate: allowlist column must be -, filter or core:<name>" >&2; exit 2 ;;
    esac
    out="$GATE_TMP/out"
    : > "$out"
    if [ "$mode" = shim ]; then
        script="$(write_shim "$gate" "${roots[@]}")"
        bash "$script" > "$out" 2>&1 || status=1
    elif [ "$mode" = each ]; then
        for r in "${roots[@]}"; do
            bash "$script" "${flags[@]}" "$r" >> "$out" 2>&1 || status=1
        done
    else
        bash "$script" "${flags[@]}" "${roots[@]}" > "$out" 2>&1 || status=1
    fi
    if [ "$allow" = filter ] && [ -s "$allowfile" ]; then
        name="$(gate_allow_label "$gate")"
        if [ "$status" -ne 0 ] && ! grep -Eq '\.(rs|toml|sql)\b' "$out"; then
            cat "$out"
            exit 1
        fi
        if gate_filter_hits "$out" "$allowfile" > "$GATE_TMP/kept"; then
            echo "$gate: OK (every remaining hit is listed in $name)"
            exit 0
        fi
        cat "$GATE_TMP/kept"
        echo "$gate: FAILED (hits outside $name, or stale entries)"
        exit 1
    fi
    cat "$out"
    exit "$status"
}

write_shim() {
    local gate="$1" dir="$GATE_TMP/shim/scripts"
    shift
    mkdir -p "$dir/lib"
    cp "$CORE/scripts/$gate.sh" "$dir/$gate.sh"
    {
        printf 'GATE_ROOT=%q\n' "$GATE_ROOT"
        printf 'SHIM_ROOTS=(%s)\n' "$(printf '%q ' "$@")"
        printf '. %q\n' "$TEMPLATE_ROOT/scripts/lib/gate.sh"
        cat <<'SH'
GATE_ARGS=()
GATE_PATHS=()
GATE_SCOPED=0
gate_scope_parse() { GATE_ARGS=("$@"); }
gate_full_mode() { true; }
gate_require_one_scope() { :; }
gate_pass_if_empty() { :; }
gate_roots() { printf '%s\n' "${SHIM_ROOTS[@]}"; }
gate_touching() { printf '%s\n' "${SHIM_ROOTS[@]}"; }
gate_filter() { cat; }
gate_files() {
    local spec f s
    local -a globs=()
    for spec in "$@"; do globs+=("${spec##*/}"); done
    while IFS= read -r f; do
        for s in "${globs[@]}"; do
            # shellcheck disable=SC2254
            case "${f##*/}" in $s) printf '%s\n' "$f"; break ;; esac
        done
    done < <(GATE_ROOT="$GATE_ROOT" gate_files_under "${SHIM_ROOTS[@]}" | grep -Ev '(^|/)(tests|target)/')
}
SH
    } > "$dir/lib/gate-scope.sh"
    printf '%s\n' "$dir/$gate.sh"
}

gate_allow_label() {
    printf '<package>/gates/%s.allow\n' "$1"
}

self_test() {
    core_present core-gate
    gate_tmp
    local t="$GATE_TMP/tree"
    gate_plant "$t" Cargo.toml '[package]' 'name = "fixture"'
    gate_plant "$t" src/stringly.rs 'pub fn parse() -> Result<(), String> {' '    Ok(())' '}'
    gate_plant "$t" src/spawner.rs 'pub fn go() {' '    tokio::spawn(async {});' '}'
    gate_expect fail "filter gate reports a planted hit" env GATE_ROOT="$t" bash "$0" lint-stringly-errors src
    gate_plant "$t" gates/lint-stringly-errors.allow 'src/stringly.rs'
    gate_expect pass "filter gate drops a listed hit" env GATE_ROOT="$t" bash "$0" lint-stringly-errors src
    gate_plant "$t" gates/lint-stringly-errors.allow 'src/stringly.rs' 'src/gone.rs'
    gate_expect fail "filter gate fails a stale entry" env GATE_ROOT="$t" bash "$0" lint-stringly-errors src
    gate_expect fail "core-allowlist gate reports a planted hit" env GATE_ROOT="$t" bash "$0" lint-owned-tasks src
    gate_plant "$t" gates/lint-owned-tasks.allow 'src/spawner.rs'
    gate_expect pass "core-allowlist gate reads the per-package list" env GATE_ROOT="$t" bash "$0" lint-owned-tasks src
    gate_self_test_done core-gate
}

case "${1:-}" in
    --self-test) self_test ;;
    --list) awk '!/^[[:space:]]*(#|$)/ { print $1 }' "$TABLE" ;;
    ''|-*) echo "usage: $0 GATE [ROOT...] | --list | --self-test" >&2; exit 2 ;;
    *) run_gate "$@" ;;
esac
