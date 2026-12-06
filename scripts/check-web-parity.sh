#!/usr/bin/env bash
# The template's UI is level with the web repository's at one recorded sha,
# less the CRM, Pages and SEO destinations. Reads only this tree, so CI needs
# no access to web. Fails when:
#   - extensions/ui/WEB_PARITY_REF is not one 40-character sha, or the ledger
#     (docs/ui/web-parity.tsv, written by scripts/ui/web-parity-ledger.py) was
#     generated at another one;
#   - a ledger row is not four tab-separated fields, has a state other than
#     same, adapted, moved or excluded (a pending row is web work the tree has
#     not taken), or names a path the tree lacks: the web path of a same or
#     adapted row, the template path of a moved row;
#   - a tracked file matches a pattern of scripts/web-parity-exemptions.txt.
# Later web commits arrive through scripts/ui/web-sync.sh, which moves the
# sha and the ledger in the commit that brings the tree level.
#   scripts/check-web-parity.sh              check the repository
#   scripts/check-web-parity.sh --self-test  run the gate over fixture cases
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib/gate.sh"
LC_ALL=C
export LC_ALL
REF=extensions/ui/WEB_PARITY_REF
LEDGER=docs/ui/web-parity.tsv
EXEMPT=scripts/web-parity-exemptions.txt
ROOTS=(extensions/ui extensions/mobile docs/ui scripts/ui scripts/mobile)

if [ "${1:-}" = --self-test ]; then
    gate_tmp
    t="$GATE_TMP/tree"
    sha=0123456789abcdef0123456789abcdef01234567
    head=("# web $sha" "# ref $sha" "web_path	state	template_path	note")
    gate_plant "$t" "$REF" "$sha"
    gate_plant "$t" "$EXEMPT" '# CRM' '^extensions/ui/crm/'
    gate_plant "$t" extensions/ui/a.rs 'a'
    gate_plant "$t" extensions/ui/home/b.rs 'b'
    gate_plant "$t" "$LEDGER" "${head[@]}" 'extensions/ui/a.rs	same		' \
        'extensions/ui/b.rs	moved	extensions/ui/home/b.rs	' 'extensions/ui/crm/c.rs	excluded		CRM'
    gate_expect pass "a level ledger" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" "$REF" 1123456789abcdef0123456789abcdef01234567
    gate_expect fail "a ledger generated at another sha" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" "$REF" "$sha"
    gate_plant "$t" "$LEDGER" "${head[@]}" 'extensions/ui/a.rs	pending		web changed it after the ref'
    gate_expect fail "a pending row" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" "$LEDGER" "${head[@]}" 'extensions/ui/gone.rs	adapted		'
    gate_expect fail "a row whose file is gone" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" "$LEDGER" "${head[@]}" 'extensions/ui/b.rs	moved	extensions/ui/away/b.rs	'
    gate_expect fail "a moved row whose home is gone" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" "$LEDGER" "${head[@]}" 'extensions/ui/a.rs	same		'
    gate_plant "$t" extensions/ui/crm/c.rs 'c'
    gate_expect fail "an excluded path in the tree" env GATE_ROOT="$t" bash "$0"
    gate_self_test_done check-web-parity
fi

cd "$GATE_ROOT" || exit 2
fail=0
bad() { echo "check-web-parity: $*"; fail=1; }
for f in "$REF" "$LEDGER" "$EXEMPT"; do
    [ -f "$f" ] || { echo "check-web-parity: $f is missing"; exit 1; }
done
ref="$(tr -d '[:space:]' < "$REF")"
[[ "$ref" =~ ^[0-9a-f]{40}$ ]] || bad "$REF is not one 40-character sha"
at="$(sed -n '1s/^# web //p' "$LEDGER")"
[ "$at" = "$ref" ] || bad "$LEDGER was generated at ${at:-no sha}, $REF says $ref"

gate_tmp
gate_files_under "${ROOTS[@]}" > "$GATE_TMP/files"
awk -F'\t' -v ledger="$LEDGER" -v files="$GATE_TMP/files" '
    BEGIN { while ((getline line < files) > 0) have[line] = 1 }
    /^#/ || FNR <= 3 { next }
    NF != 4 { print "check-web-parity: " ledger ":" FNR ": expected 4 tab-separated fields, found " NF; errs++; next }
    $2 == "pending" { pending++; next }
    $2 == "excluded" { next }
    $2 == "moved" { if (!($3 in have)) { print "check-web-parity: " ledger ":" FNR ": " $1 " moved to " $3 ", which the tree lacks"; errs++ }; next }
    $2 == "same" || $2 == "adapted" { if (!($1 in have)) { print "check-web-parity: " ledger ":" FNR ": " $1 " is " $2 " but the tree lacks it"; errs++ }; next }
    { print "check-web-parity: " ledger ":" FNR ": state " $2 " is not same, adapted, moved, pending or excluded"; errs++ }
    END {
        if (pending) { print "check-web-parity: " pending " pending rows in " ledger " (web work the tree has not taken)"; errs++ }
        exit errs ? 1 : 0
    }' "$LEDGER" || fail=1

grep -vE '^[[:space:]]*(#|$)' "$EXEMPT" > "$GATE_TMP/patterns"
if [ -s "$GATE_TMP/patterns" ] && grep -Ef "$GATE_TMP/patterns" "$GATE_TMP/files" > "$GATE_TMP/excluded"; then
    sed "s|^|check-web-parity: excluded by $EXEMPT but in the tree: |" "$GATE_TMP/excluded"
    fail=1
fi

[ "$fail" -eq 0 ] || { echo "check-web-parity: FAILED"; exit 1; }
echo "check-web-parity: OK, level with web ${ref:0:9}"
