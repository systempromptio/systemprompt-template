#!/usr/bin/env bash
# Gate U4 (budgets only tighten): extensions/ui/budgets.json holds the commit
# time p95 and max and the mount bound per scripted flow, and the cold start,
# all read by the motion audit (extensions/ui/tools/motion-audit), which fails
# when a measurement exceeds a frozen budget. This gate refuses a change that
# loosens the file: a number that grows, a flow or a field that goes away,
# or "provisional" set back to true once it was false. A new flow is fine,
# and so is dropping a whole flow the audit no longer runs (its id named
# nowhere under extensions/ui/tools/motion-audit/src), as the native bar
# retired the flights.
# The working tree is compared with HEAD, or when they agree HEAD with its
# first parent, so the gate catches the change before and after its commit.
# BUDGETS_BASE=<rev> names the revision to compare with instead.
#   scripts/check-ui-budgets.sh              check the repository
#   scripts/check-ui-budgets.sh --self-test  run the gate over fixtures
set -euo pipefail
LC_ALL=C
export LC_ALL

file="extensions/ui/budgets.json"

# compare OLD NEW [RETIRED-JSON]: prints each loosening; returns 1 when
# there is one. RETIRED-JSON is an array of flow ids the audit dropped.
compare() {
    local retired="${3:-[]}"
    jq -e . "$1" > /dev/null || { echo "check-ui-budgets: $1 is not JSON" >&2; return 1; }
    jq -e . "$2" > /dev/null || { echo "check-ui-budgets: $2 is not JSON" >&2; return 1; }
    local out
    out="$(jq -rn --slurpfile old "$1" --slurpfile new "$2" --argjson retired "$retired" '
        ($old[0]) as $o | ($new[0]) as $n
        | [ (if ($o.provisional == false) and ($n.provisional != false) then "provisional went back to true" else empty end),
            (if ($n.cold_start_ms | type) != "number" then "cold_start_ms is missing"
             elif $n.cold_start_ms > $o.cold_start_ms then "cold_start_ms \($o.cold_start_ms) -> \($n.cold_start_ms)" else empty end),
            ($o.flows | to_entries[] | .key as $f
             | select(($n.flows[$f] != null) or (($retired | index($f)) == null))
             | .value | to_entries[] | .key as $k | .value as $v
             | ($n.flows[$f][$k]) as $w
             | if $w == null then "\($f).\($k) was removed"
               elif ($w | type) != "number" then "\($f).\($k) is not a number"
               elif $w > $v then "\($f).\($k) \($v) -> \($w)" else empty end),
            ($n.flows | to_entries[] | .key as $f | .value | to_entries[]
             | select((.value | type) != "number" or .value < 0) | "\($f).\(.key) is not a number of zero or more")
          ] | .[]')"
    if [ -n "$out" ]; then
        printf 'check-ui-budgets: loosened: %s\n' "$out" >&2
        return 1
    fi
}

# retired OLD NEW: a JSON array of the flows OLD has and NEW drops whose id
# the motion audit's source no longer names.
retired() {
    local id ids=()
    while IFS= read -r id; do
        [ -n "$id" ] || continue
        grep -rqF "\"$id\"" extensions/ui/tools/motion-audit/src || ids+=("$id")
    done < <(jq -rn --slurpfile old "$1" --slurpfile new "$2" \
        '$old[0].flows | keys[] | select($new[0].flows[.] == null)')
    printf '%s\n' "${ids[@]}" | jq -Rsc 'split("\n") | map(select(. != ""))'
}

check() {
    local root="$1" tmp_old base
    cd "$root"
    [ -f "$file" ] || { echo "check-ui-budgets: $file is missing" >&2; return 1; }
    tmp_old="$(mktemp)"
    # Why: expand now; the local is gone by the time the RETURN trap runs.
    trap "rm -f '$tmp_old'" RETURN
    if [ -n "${BUDGETS_BASE:-}" ]; then base="$BUDGETS_BASE"
    elif git cat-file -e "HEAD:$file" 2> /dev/null && ! git diff --quiet HEAD -- "$file"; then base=HEAD
    else base=HEAD~1
    fi
    if ! git cat-file -e "$base:$file" 2> /dev/null; then
        jq -e . "$file" > /dev/null || { echo "check-ui-budgets: $file is not JSON" >&2; return 1; }
        echo "check-ui-budgets: OK, $file is new at $base, nothing to compare with"
        return 0
    fi
    git show "$base:$file" > "$tmp_old"
    if compare "$tmp_old" "$file" "$(retired "$tmp_old" "$file")"; then
        echo "check-ui-budgets: OK, $file is no looser than at $base"
    else
        echo "check-ui-budgets: FAILED, $file loosens a budget against $base" >&2
        return 1
    fi
}

st_pass=0
st_wrong=0
case_() {
    local name="$1" expect="$2" new="$tmp/$1.json" got
    jq "$3" "$tmp/base.json" > "$new"
    if compare "$tmp/base.json" "$new" "${4:-[]}" > "$tmp/$1.log" 2>&1; then got=pass; else got=fail; fi
    if [ "$got" = "$expect" ]; then st_pass=$((st_pass + 1)); echo "  ok    $name ($got)"
    else st_wrong=$((st_wrong + 1)); echo "  WRONG $name: expected $expect, got $got"; sed 's/^/        /' "$tmp/$1.log"; fi
}

self_test() {
    printf '%s\n' '{"provisional":false,"cold_start_ms":400,"flows":{"hello":{"commit_p95_ms":4,"commit_max_ms":8,"mounts_max":8}}}' > "$tmp/base.json"
    case_ unchanged pass '.'
    case_ tightened pass '.flows.hello.commit_p95_ms = 3 | .cold_start_ms = 350'
    case_ new-flow pass '.flows.chat = {"commit_p95_ms":4,"commit_max_ms":8,"mounts_max":20}'
    case_ p95-loosened fail '.flows.hello.commit_p95_ms = 5'
    case_ mounts-loosened fail '.flows.hello.mounts_max = 9'
    case_ cold-start-loosened fail '.cold_start_ms = 401'
    case_ flow-removed fail '.flows = {}'
    case_ retired-flow-removed pass '.flows = {}' '["hello"]'
    case_ other-flow-retired fail '.flows = {}' '["chat"]'
    case_ retired-flow-kept-loosened fail '.flows.hello.mounts_max = 9' '["hello"]'
    case_ field-removed fail 'del(.flows.hello.commit_max_ms)'
    case_ back-to-provisional fail '.provisional = true'
    case_ not-a-number fail '.flows.hello.commit_max_ms = "8"'
}

case "${1:-}" in
    --self-test)
        tmp="$(mktemp -d)"
        # Why: expand now; tmp is gone from scope by the time the EXIT trap runs.
        trap "rm -rf '$tmp'" EXIT
        echo "check-ui-budgets: self-test"
        self_test
        echo "check-ui-budgets: self-test $st_pass passed, $st_wrong wrong"
        [ "$st_wrong" -eq 0 ]
        ;;
    '') check "$(cd "$(dirname "$0")/.." && pwd)" ;;
    *) echo "usage: scripts/check-ui-budgets.sh [--self-test]" >&2; exit 2 ;;
esac
