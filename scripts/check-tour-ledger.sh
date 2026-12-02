#!/usr/bin/env bash
# The desktop tour's ledgers (stage F3, criterion U5). Fails when:
#   PORTED.tsv  a row of the old tour (extensions/harness/tests/tour/states.txt)
#               is missing, listed twice or under another slug; a row's status
#               is not ported, not-yet or n/a, or has no detail; a ported row
#               names a state the registry lacks; a row is not in states.txt.
#   SCREENS.tsv a screen the registry names lacks a loading, empty, error or
#               offline row; a kind is not one of those or streaming, partial,
#               refused; a row names a state the registry lacks, or gives none
#               without a dated reason ("YYYY-MM-DD why"); a screen is listed
#               the registry does not name; a screen and kind appear twice.
#   KNOWN.tsv   a known failure (one assertion the tour checks on its own and
#               does not fail on) is not five tab-separated fields: the
#               expectation, the rule (kind@target as the tour names it, or
#               focus_order), the date it was found (YYYY-MM-DD, not in the
#               future), the lane that owns the fix (F3-B1 and the like) and
#               what fails; or it is stale: its expectation file is gone, the
#               rule is no longer in it, or it is listed twice. The tour itself
#               fails on an entry whose assertion now holds.
# The registry is read from the source (hosts/desktop-tour/src/tour/registry*.rs:
# the id: and screen: fields), so the gate needs no build.
#   scripts/check-tour-ledger.sh              check the repository
#   scripts/check-tour-ledger.sh --self-test  run the gate over fixture cases
set -euo pipefail
LC_ALL=C
export LC_ALL

states_txt=extensions/harness/tests/tour/states.txt
ported=extensions/ui/hosts/desktop-tour/tour/PORTED.tsv
screens=extensions/ui/hosts/desktop-tour/tour/SCREENS.tsv
known=extensions/ui/hosts/desktop-tour/tour/KNOWN.tsv
tour_dir=extensions/ui/hosts/desktop-tour/tour
registry_dir=extensions/ui/hosts/desktop-tour/src/tour
registry=$registry_dir/registry.rs

check() {
    local root="$1" f ids names
    for f in "$states_txt" "$ported" "$screens" "$registry"; do
        [ -f "$root/$f" ] || { echo "check-tour-ledger: $f is missing"; return 1; }
    done
    ids="$(sed -n 's/^[[:space:]]*id: "\([^"]*\)",*$/\1/p' "$root/$registry_dir"/registry*.rs | tr '\n' ' ')"
    names="$(sed -n 's/^[[:space:]]*screen: "\([^"]*\)",*$/\1/p' "$root/$registry_dir"/registry*.rs | sort -u | tr '\n' ' ')"
    awk -F'\t' -v ids="$ids" -v names="$names" -v old="$root/$states_txt" \
        -v pf="$ported" -v sf="$screens" '
        function bad(msg) { print "check-tour-ledger: " msg; errs++ }
        BEGIN {
            n = split(ids, a, " "); for (i = 1; i <= n; i++) id[a[i]] = 1
            n = split(names, a, " "); for (i = 1; i <= n; i++) screen[a[i]] = 1
            while ((getline line < old) > 0) {
                if (line ~ /^[[:space:]]*(#|$)/) continue
                split(line, p, "|"); r = p[1]; s = p[2]
                gsub(/^[[:space:]]+|[[:space:]]+$/, "", r); gsub(/^[[:space:]]+|[[:space:]]+$/, "", s)
                slug[r] = s; rows[++nr] = r
            }
            split("loading empty error offline", req, " ")
            for (k in req) { kind[req[k]] = 1; required[req[k]] = 1 }
            kind["streaming"] = kind["partial"] = kind["refused"] = 1
        }
        FNR == 1 { file = (FILENAME ~ /PORTED/) ? pf : sf; next }
        /^[[:space:]]*$/ { next }
        file == pf {
            if (NF != 4) { bad(pf ":" FNR ": expected 4 tab-separated fields, found " NF); next }
            if (!($1 in slug)) { bad(pf ":" FNR ": row " $1 " is not in states.txt"); next }
            if (seen[$1]++) bad(pf ":" FNR ": row " $1 " is listed twice")
            if ($2 != slug[$1]) bad(pf ":" FNR ": row " $1 " is " slug[$1] " in states.txt, not " $2)
            if ($3 !~ /^(ported|not-yet|n\/a)$/) bad(pf ":" FNR ": row " $1 ": status " $3 " is not ported, not-yet or n/a")
            if ($4 == "") bad(pf ":" FNR ": row " $1 ": no detail")
            if ($3 == "ported" && !($4 in id)) bad(pf ":" FNR ": row " $1 " names state " $4 ", which the registry lacks")
            next
        }
        {
            if (NF != 4) { bad(sf ":" FNR ": expected 4 tab-separated fields, found " NF); next }
            if (!($1 in screen)) bad(sf ":" FNR ": screen " $1 " is not in the registry")
            if (!($2 in kind)) bad(sf ":" FNR ": kind " $2 " is not a state kind")
            if (has[$1, $2]++) bad(sf ":" FNR ": " $1 " " $2 " is listed twice")
            if ($3 == "-") {
                if ($4 !~ /^[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9] [^ ]/)
                    bad(sf ":" FNR ": " $1 " " $2 ": no state and no dated reason")
            } else if (!($3 in id)) bad(sf ":" FNR ": " $1 " " $2 " names state " $3 ", which the registry lacks")
        }
        END {
            for (i = 1; i <= nr; i++) if (!(rows[i] in seen)) bad(pf ": row " rows[i] " (" slug[rows[i]] ") of states.txt is missing")
            for (s in screen) for (k in required) if (!((s, k) in has)) bad(sf ": screen " s " has no " k " state")
            if (errs) exit 1
            print "check-tour-ledger: OK, " nr " old rows and every registered screen accounted for"
        }' "$root/$ported" "$root/$screens" || return 1
    check_known "$root"
}

# The rules one expectation keeps, one per line as the tour names them:
# kind, then @ and the first of within, list, node or opener it gives.
rules_of() {
    awk '
        /"layout": \[/ { inside = 1; next }
        inside && /^  \]/ { inside = 0 }
        !inside { next }
        /"rule": "/ { split($0, q, "\""); kind = q[4]; target = "" }
        /"(within|list|node|opener)": "/ { if (target == "") { split($0, q, "\""); target = q[4] } }
        /^    }/ { if (kind != "") print (target == "" ? kind : kind "@" target); kind = "" }
    ' "$1"
}

check_known() {
    local root="$1" today line n=0 errs=0 expect rule since owner what file dups
    [ -f "$root/$known" ] || return 0
    today="$(date +%F)"
    while IFS= read -r line; do
        n=$((n + 1))
        [ "$n" -gt 1 ] || continue
        [ -n "$line" ] || continue
        if [ "$(printf '%s' "$line" | awk -F'\t' '{ print NF }')" -ne 5 ]; then
            echo "check-tour-ledger: $known:$n: expected 5 tab-separated fields"; errs=$((errs + 1)); continue
        fi
        IFS="$(printf '\t')" read -r expect rule since owner what <<EOF
$line
EOF
        file="$root/$tour_dir/$expect.expect.json"
        if ! printf '%s' "$since" | grep -Eq '^[0-9]{4}-[0-9]{2}-[0-9]{2}$' || [[ "$since" > "$today" ]]; then
            echo "check-tour-ledger: $known:$n: $expect $rule: the date $since is not a past YYYY-MM-DD"; errs=$((errs + 1))
        fi
        if ! printf '%s' "$owner" | grep -Eq '^[A-Z][A-Z0-9]*-[A-Z0-9]+$'; then
            echo "check-tour-ledger: $known:$n: $expect $rule: owner $owner names no lane"; errs=$((errs + 1))
        fi
        [ -n "$what" ] || { echo "check-tour-ledger: $known:$n: $expect $rule: says nothing of what fails"; errs=$((errs + 1)); }
        if [ ! -f "$file" ]; then
            echo "check-tour-ledger: $known:$n: stale, no expectation $expect"; errs=$((errs + 1))
        elif [ "$rule" != focus_order ] && ! grep -qxF "$rule" <<< "$(rules_of "$file")"; then
            echo "check-tour-ledger: $known:$n: stale, $expect has no rule $rule"; errs=$((errs + 1))
        fi
    done < "$root/$known"
    dups="$(tail -n +2 "$root/$known" | cut -f1,2 | sort | uniq -d)"
    [ -z "$dups" ] || { echo "check-tour-ledger: $known: listed twice: $dups"; errs=$((errs + 1)); }
    [ "$errs" -eq 0 ] || return 1
    echo "check-tour-ledger: OK, $((n - 1)) known failures dated, owned and current"
}

st_pass=0
st_wrong=0
case_() {
    local name="$1" expect="$2" dir="$tmp/$1" got
    cp -R "$base" "$dir"
    (cd "$dir" && eval "$3")
    if check "$dir" > "$dir.log" 2>&1; then got=pass; else got=fail; fi
    if [ "$got" = "$expect" ]; then st_pass=$((st_pass + 1)); echo "  ok    $name ($got)"
    else st_wrong=$((st_wrong + 1)); echo "  WRONG $name: expected $expect, got $got"; sed 's/^/        /' "$dir.log"; fi
}

self_test() {
    mkdir -p "$base/$(dirname "$states_txt")" "$base/$(dirname "$ported")" "$base/$(dirname "$registry")"
    printf '# header\n01|signin-gate|Sign-in|launch|-|-|-\n02|signin-paste|Paste|manual|-|-|-\n' > "$base/$states_txt"
    printf '    TourState {\n        id: "signin-gate",\n        screen: "signin",\n    },\n    TourState {\n        id: "signin-loading",\n        screen: "signin",\n    },\n' > "$base/$registry"
    printf 'row\tslug\tstatus\tdetail\n01\tsignin-gate\tported\tsignin-gate\n02\tsignin-paste\tnot-yet\tF3 wave D\n' > "$base/$ported"
    printf 'screen\tkind\tstate\tnote\nsignin\tloading\tsignin-loading\t\nsignin\tempty\tsignin-gate\t\nsignin\terror\t-\t2026-11-29 nothing fails\nsignin\toffline\t-\t2026-11-29 no request\n' > "$base/$screens"
    case_ clean pass ':'
    case_ old-row-missing fail "sed -i.bak '/^02/d' $ported"
    case_ old-row-twice fail "printf '02\tsignin-paste\tn/a\tgone\n' >> $ported"
    case_ wrong-slug fail "sed -i.bak 's/^02\tsignin-paste/02\tsignin-code/' $ported"
    case_ unknown-row fail "printf '99\tnope\tn/a\tgone\n' >> $ported"
    case_ bad-status fail "sed -i.bak 's/not-yet/later/' $ported"
    case_ ported-unknown-state fail "sed -i.bak 's/ported\tsignin-gate/ported\tsignin-nowhere/' $ported"
    case_ screen-without-loading fail "sed -i.bak '/loading/d' $screens"
    case_ undated-not-applicable fail "sed -i.bak 's/2026-11-29 nothing fails/nothing fails/' $screens"
    case_ screen-unknown-state fail "sed -i.bak 's/signin-loading/signin-spinner/' $screens"
    case_ unregistered-screen fail "printf 'drive\tloading\t-\t2026-11-29 later\n' >> $screens"
    case_ unknown-kind fail "printf 'signin\tbusy\t-\t2026-11-29 later\n' >> $screens"
    case_ optional-kind pass "printf 'signin\trefused\tsignin-gate\t\n' >> $screens"
    mkdir -p "$base/$tour_dir/signin"
    printf '{\n  "story": "signin-gate",\n  "layout": [\n    {\n      "rule": "min_size",\n      "min": 44\n    },\n    {\n      "rule": "focused",\n      "node": "token"\n    }\n  ]\n}\n' > "$base/$tour_dir/signin/signin-gate.expect.json"
    printf 'expect\trule\tsince\towner\tfailure\nsignin/signin-gate\tmin_size\t2026-11-30\tF3-D1\tthe paste field is 20 pt tall\n' > "$base/$known"
    case_ known-clean pass ':'
    case_ known-focus-order pass "printf 'signin/signin-gate\tfocus_order\t2026-11-30\tF3-D1\tTab skips the field\n' >> $known"
    case_ known-undated fail "sed -i.bak 's/2026-11-30/soon/' $known"
    case_ known-future fail "sed -i.bak 's/2026-11-30/2999-01-01/' $known"
    case_ known-no-owner fail "sed -i.bak 's/F3-D1/someone/' $known"
    case_ known-no-reason fail "sed -i.bak 's/tall$//' $known && sed -i.bak 's/\tthe paste field is 20 pt $/\t/' $known"
    case_ known-short fail "printf 'signin/signin-gate\tmin_size\n' >> $known"
    case_ known-stale-rule fail "sed -i.bak 's/\tmin_size\t/\tone_primary\t/' $known"
    case_ known-stale-target fail "printf 'signin/signin-gate\tfocused@field\t2026-11-30\tF3-D1\tfocus lands elsewhere\n' >> $known"
    case_ known-target pass "printf 'signin/signin-gate\tfocused@token\t2026-11-30\tF3-D1\tfocus lands elsewhere\n' >> $known"
    case_ known-stale-file fail "printf 'signin/gone\tmin_size\t2026-11-30\tF3-D1\tgone\n' >> $known"
    case_ known-twice fail "tail -n 1 $known >> $known"
    case_ second-registry pass "printf '    TourState {\n        id: \"signin-paste\",\n        screen: \"signin\",\n    },\n' > $registry_dir/registry_more.rs && sed -i.bak 's/not-yet\tF3 wave D/ported\tsignin-paste/' $ported"
}

self="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
case "${1:-}" in
    --self-test)
        tmp="$(mktemp -d)"
        # Why: expand now; tmp is gone from scope by the time the EXIT trap runs.
        trap "rm -rf '$tmp'" EXIT
        base="$tmp/base"
        mkdir -p "$base"
        echo "check-tour-ledger: self-test"
        self_test
        echo "check-tour-ledger: self-test $st_pass passed, $st_wrong wrong"
        [ "$st_wrong" -eq 0 ]
        ;;
    '') check "$(cd "$(dirname "$self")/.." && pwd)" ;;
    *) echo "usage: scripts/check-tour-ledger.sh [--self-test]" >&2; exit 2 ;;
esac