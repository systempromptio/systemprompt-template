#!/usr/bin/env bash
# Exemption lists only shrink. Every scripts/*-exemptions.txt and every
# per-package <package>/gates/*.allow has a ceiling in
# scripts/exemption-ceilings.txt (`path count`, entries being the lines that
# are neither blank nor comments). The gate fails when a list has more entries
# than its ceiling, has no ceiling, or has fewer: a list that shrank lowers its
# ceiling in the same change (--lower rewrites every ceiling down to its
# count; it never raises one). A ceiling whose list is gone fails too, and so
# does a per-package allowlist with no entries left: delete the file and its
# ceiling.
#
#   scripts/check-exemption-ratchet.sh [--lower | --self-test]
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib/gate.sh"
CEILINGS=scripts/exemption-ceilings.txt

if [ "${1:-}" = --self-test ]; then
    gate_tmp
    t="$GATE_TMP/tree"
    gate_plant "$t" scripts/a-exemptions.txt '# why' 'one' 'two'
    gate_plant "$t" pkg/Cargo.toml '[package]'
    gate_plant "$t" pkg/gates/lint-x.allow 'src/a.rs'
    gate_plant "$t" "$CEILINGS" 'scripts/a-exemptions.txt 2' 'pkg/gates/lint-x.allow 1'
    gate_expect pass "counts at their ceilings" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" scripts/a-exemptions.txt 'one' 'two' 'three'
    gate_expect fail "a list above its ceiling" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" scripts/a-exemptions.txt 'one'
    gate_expect fail "a list below its ceiling" env GATE_ROOT="$t" bash "$0"
    gate_expect pass "--lower records the shrink" env GATE_ROOT="$t" bash "$0" --lower
    gate_expect pass "the lowered ceiling holds" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" scripts/b-exemptions.txt 'new'
    gate_expect fail "a list with no ceiling" env GATE_ROOT="$t" bash "$0"
    rm "$t/scripts/b-exemptions.txt"
    gate_plant "$t" pkg/gates/lint-x.allow '# nothing left'
    gate_plant "$t" "$CEILINGS" 'scripts/a-exemptions.txt 1' 'pkg/gates/lint-x.allow 0'
    gate_expect fail "an emptied per-package allowlist" env GATE_ROOT="$t" bash "$0"
    gate_self_test_done check-exemption-ratchet
fi

cd "$GATE_ROOT" || exit 2
count() { grep -cvE '^[[:space:]]*(#|$)' "$1"; }
declare -A ceiling
if [ -f "$CEILINGS" ]; then
    while read -r path n; do
        case "$path" in ''|'#'*) continue ;; esac
        ceiling["$path"]="$n"
    done < "$CEILINGS"
fi
mapfile -t lists < <(gate_files_under 'scripts/*-exemptions.txt' 'gates/*.allow' '*/gates/*.allow')

if [ "${1:-}" = --lower ]; then
    {
        echo "# Ceilings for scripts/check-exemption-ratchet.sh: path, entry count."
        for f in "${lists[@]}"; do
            n="$(count "$f")"
            [ -n "${ceiling[$f]:-}" ] && [ "${ceiling[$f]}" -lt "$n" ] && n="${ceiling[$f]}"
            [ -n "${ceiling[$f]:-}" ] && printf '%s %s\n' "$f" "$n"
        done
    } > "$CEILINGS.new"
    mv "$CEILINGS.new" "$CEILINGS"
    echo "check-exemption-ratchet: ceilings lowered (none raised; a new list is added by hand)"
    exit 0
fi

fail=0
declare -A seen
for f in "${lists[@]}"; do
    seen["$f"]=1
    n="$(count "$f")"
    max="${ceiling[$f]:-}"
    if [ "$n" -eq 0 ] && [[ "$f" == gates/*.allow || "$f" == */gates/*.allow ]]; then
        echo "check-exemption-ratchet: $f has no entries left; delete it and its line in $CEILINGS"
        fail=1
    elif [ -z "$max" ]; then
        echo "check-exemption-ratchet: $f has no ceiling in $CEILINGS (add: $f $n, and justify it in review)"
        fail=1
    elif [ "$n" -gt "$max" ]; then
        echo "check-exemption-ratchet: $f grew to $n entries; its ceiling is $max. Fix the new hit instead of listing it."
        fail=1
    elif [ "$n" -lt "$max" ]; then
        echo "check-exemption-ratchet: $f shrank to $n entries; lower its ceiling (scripts/check-exemption-ratchet.sh --lower)"
        fail=1
    fi
done
for f in "${!ceiling[@]}"; do
    [ -n "${seen[$f]:-}" ] || { echo "check-exemption-ratchet: $CEILINGS names $f, which is gone; delete the line"; fail=1; }
done
[ "$fail" -eq 0 ] || exit 1
echo "check-exemption-ratchet: OK (${#lists[@]} lists at their ceilings)"
