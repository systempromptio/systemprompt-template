#!/usr/bin/env bash
# The DynWork parity ledger (docs/ui/dynwork-parity.tsv): one row per DynWork
# test, source file, contract and string table the port has to replace. Fails
# when a row is not six tab-separated fields; a kind is not test, source,
# contract or strings; a status is not todo, done or absent; a source is listed
# twice; a done row names no target or a target path that does not exist (a
# target written core:<path> is looked up at the pinned rev, bridge/CORE_REF, in
# the first of CORE_DIR, ../systemprompt-core and ../core-future that holds that
# commit, and is taken on trust with a count when none does); an
# absent row gives no dated reason ("YYYY-MM-DD why"). With --strict a todo row
# fails too: the close-out of the port runs it that way.
#   scripts/check-dynwork-parity.sh              check the repository
#   scripts/check-dynwork-parity.sh --strict     no todo row may remain
#   scripts/check-dynwork-parity.sh --self-test  run the gate over fixture cases
set -euo pipefail
LC_ALL=C
export LC_ALL

ledger=docs/ui/dynwork-parity.tsv

check() {
    local root="$1" strict="$2"
    [ -f "$root/$ledger" ] || { echo "check-dynwork-parity: $ledger is missing"; return 1; }
    local core="" ref="" candidate
    [ -f "$root/bridge/CORE_REF" ] && ref="$(tr -d '[:space:]' < "$root/bridge/CORE_REF")"
    for candidate in "${CORE_DIR:-}" "$root/../systemprompt-core" "$root/../core-future"; do
        [ -n "$candidate" ] && [ -n "$ref" ] || continue
        if git -C "$candidate" cat-file -e "$ref^{commit}" 2>/dev/null; then core="$candidate"; break; fi
    done
    awk -F'\t' -v root="$root" -v strict="$strict" -v core="$core" -v ref="$ref" '
        function bad(msg) { print "check-dynwork-parity: line " FNR ": " msg; errs++ }
        function exists(path,   cmd, rc, base) {
            base = root
            if (path ~ /^core:/) {
                if (core == "") { trusted++; return 1 }
                cmd = "git -C \"" core "\" cat-file -e \"" ref ":" substr(path, 6) "\" 2>/dev/null"
                rc = system(cmd); close(cmd); return rc == 0
            }
            cmd = "test -e \"" base "/" path "\""; rc = system(cmd); close(cmd); return rc == 0
        }
        FNR == 1 { next }
        /^[[:space:]]*$/ { next }
        NF != 6 { bad("expected 6 fields, found " NF); next }
        {
            if ($1 !~ /^(test|source|contract|strings)$/) bad("unknown kind " $1)
            if (seen[$2]++) bad("listed twice: " $2)
            if ($5 == "todo") { todo++; if (strict == "1") bad("still todo: " $2) }
            else if ($5 == "done") {
                if ($6 == "") bad("done without a target: " $2)
                else { n = split($6, t, " "); for (i = 1; i <= n; i++) if (!exists(t[i])) bad("target does not exist: " t[i]) }
            }
            else if ($5 == "absent") { if ($6 !~ /^[0-9]{4}-[0-9]{2}-[0-9]{2} .+/) bad("absent without a dated reason: " $2) }
            else bad("unknown status " $5)
        }
        END {
            if (errs) exit 1
            if (trusted) printf "check-dynwork-parity: %d core target(s) not checked: no core checkout\n", trusted
            printf "check-dynwork-parity: ok (%d todo)\n", todo
        }
    ' "$root/$ledger"
}

self_test() {
    local tmp fails=0 hdr
    tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' RETURN
    hdr='kind\tsource\tarea\tphase\tstatus\ttarget\n'
    case_() {
        local name="$1" want="$2" body="$3" strict="${4:-0}" got=0
        rm -rf "$tmp/r"; mkdir -p "$tmp/r/docs/ui" "$tmp/r/x"; : > "$tmp/r/x/there.rs"
        printf "$hdr$body" > "$tmp/r/$ledger"
        check "$tmp/r" "$strict" >/dev/null 2>&1 || got=1
        [ "$got" = "$want" ] || { echo "self-test failed: $name"; fails=1; }
    }
    case_ "todo passes" 0 'test\ta\tdrive\t2\ttodo\t\n'
    case_ "todo fails strict" 1 'test\ta\tdrive\t2\ttodo\t\n' 1
    case_ "done with target" 0 'test\ta\tdrive\t2\tdone\tx/there.rs\n'
    case_ "done without target" 1 'test\ta\tdrive\t2\tdone\t\n'
    case_ "done missing target" 1 'test\ta\tdrive\t2\tdone\tx/gone.rs\n'
    case_ "core target without a checkout" 0 'test\ta\tdrive\t2\tdone\tcore:crates/gone.rs\n'
    mkdir -p "$tmp/core/crates"; : > "$tmp/core/crates/there.rs"
    git -C "$tmp/core" init -q && git -C "$tmp/core" add -A
    git -C "$tmp/core" -c user.name=t -c user.email=t@t commit -q -m t
    core_case() {
        local name="$1" want="$2" body="$3" got=0
        rm -rf "$tmp/r"; mkdir -p "$tmp/r/docs/ui" "$tmp/r/bridge"
        git -C "$tmp/core" rev-parse HEAD > "$tmp/r/bridge/CORE_REF"
        printf "$hdr$body" > "$tmp/r/$ledger"
        CORE_DIR="$tmp/core" check "$tmp/r" 0 >/dev/null 2>&1 || got=1
        [ "$got" = "$want" ] || { echo "self-test failed: $name"; fails=1; }
    }
    core_case "core target present" 0 'test\ta\tdrive\t2\tdone\tcore:crates/there.rs\n'
    core_case "core target missing" 1 'test\ta\tdrive\t2\tdone\tcore:crates/gone.rs\n'
    case_ "absent with reason" 0 'source\ta\tdrive\t2\tabsent\t2026-12-02 brand asset\n'
    case_ "absent without reason" 1 'source\ta\tdrive\t2\tabsent\tno\n'
    case_ "duplicate" 1 'test\ta\tdrive\t2\ttodo\t\ntest\ta\tdrive\t2\ttodo\t\n'
    case_ "bad kind" 1 'thing\ta\tdrive\t2\ttodo\t\n'
    case_ "short row" 1 'test\ta\tdrive\n'
    [ "$fails" = 0 ] && echo "check-dynwork-parity: self-test ok"
    return "$fails"
}

case "${1:-}" in
    --self-test) self_test ;;
    --strict) check . 1 ;;
    "") check . 0 ;;
    *) echo "usage: $0 [--strict|--self-test]"; exit 2 ;;
esac
