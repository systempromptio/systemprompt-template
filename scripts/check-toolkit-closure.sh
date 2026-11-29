#!/usr/bin/env bash
# Gate G6 (toolkit closure). Two halves:
#   rune  HARD: Rune is named only inside extensions/ui. Fails on a rune or
#         rune_* path or use in a .rs file, or a rune dependency in a manifest,
#         anywhere else (scripts/check-rune-pin.sh, G10, owns the pin itself).
#   gpui  REPORT ONLY until stage F3-Z, when gpui leaves: prints the lockfiles
#         that resolve gpui and the files outside extensions/harness that name
#         it, with the count, and exits 0 for this half.
# The Compose-import and core-dependency-tree checks join in F5.
#   scripts/check-toolkit-closure.sh              check the repository
#   scripts/check-toolkit-closure.sh --self-test  run the gate over fixture cases
set -euo pipefail

# Engine shared by the theme source gates (G1, G4, G5, G6). Exemption entries,
# one per line, '#' starts a comment:
#   path             every offender in that file (a trailing / means a directory)
#   path:ERE         offenders in that file whose text matches the extended regex
# An entry that matches no offender is stale and fails the gate, so a list only
# shrinks.
LC_ALL=C
export LC_ALL

# list_files ROOT DIR... : repository-relative paths of every file under DIRS.
list_files() {
    local root="$1" d
    shift
    for d in "$@"; do
        [ -d "$root/$d" ] || continue
        (cd "$root" && find "$d" \( -name .git -o -name target -o -name node_modules -o -name build \
            -o -name .gradle -o -name DerivedData \) -prune -o -type f -print)
    done
}

# hits LIST ALLOW PATH-ERE PATTERN... : path:line:text for each matching line in
# the listed files whose path matches PATH-ERE and not ALLOW.
hits() {
    local list="$1" allow="$2" paths="$3" p
    shift 3
    local args=()
    for p in "$@"; do args+=(-e "$p"); done
    grep -E "$paths" "$list" | grep -Ev "$allow" | tr '\n' '\0' \
        | (cd "$root" && xargs -0 grep -nHE "${args[@]}" /dev/null) || true
}

# judge NAME EXEMPTIONS RAW : sorts RAW, drops exempted offenders, reports the
# rest and every stale entry; returns 1 on either.
judge() {
    local name="$1" ex="$2" raw="$3" out
    [ -f "$ex" ] || { echo "$name: exemptions file $ex is missing" >&2; return 1; }
    out="$(sort -t: -k1,1 -k2,2n -u "$raw" | awk -v ex="$ex" '
        BEGIN {
            while ((getline e < ex) > 0) {
                if (e ~ /^[[:space:]]*(#|$)/) continue
                sub(/[[:space:]]+$/, "", e)
                n++; raw[n] = e; i = index(e, ":")
                if (i) { ep[n] = substr(e, 1, i - 1); er[n] = substr(e, i + 1) } else { ep[n] = e; er[n] = "" }
            }
        }
        {
            i = index($0, ":"); p = substr($0, 1, i - 1); rest = substr($0, i + 1)
            j = index(rest, ":"); ln = substr(rest, 1, j - 1); t = substr(rest, j + 1)
            hit = 0
            for (k = 1; k <= n; k++) {
                d = ep[k]
                if ((p == d || (d ~ /\/$/ && index(p, d) == 1)) && (er[k] == "" || t ~ er[k])) { used[k] = 1; hit = 1 }
            }
            if (!hit) { sub(/^[[:space:]]+/, "", t); print "O " p ":" ln ": " t }
        }
        END { for (k = 1; k <= n; k++) if (!used[k]) print "S " raw[k] }')"
    local off stale
    off="$(printf '%s\n' "$out" | sed -n 's/^O //p')"
    stale="$(printf '%s\n' "$out" | sed -n 's/^S //p')"
    if [ -z "$off" ] && [ -z "$stale" ]; then return 0; fi
    if [ -n "$off" ]; then
        echo "$name: $(printf '%s\n' "$off" | wc -l | tr -d ' ') offender(s):"
        printf '%s\n' "$off"
    fi
    if [ -n "$stale" ]; then
        echo "$name: stale exemption(s) in ${ex#"$root"/}, matching nothing; delete them:"
        printf '%s\n' "$stale"
    fi
    return 1
}

# Self-test harness: case_ NAME EXPECT(pass|fail) SNIPPET runs SNIPPET in a copy
# of the fixture tree $base, then the gate over it.
st_pass=0
st_wrong=0
case_() {
    local name="$1" expect="$2" dir="$tmp/$1" got
    cp -R "$base" "$dir"
    (cd "$dir" && eval "$3")
    if check "$dir" "$dir/ex.txt" > "$dir.log" 2>&1; then got=pass; else got=fail; fi
    if [ "$got" = "$expect" ]; then st_pass=$((st_pass + 1)); echo "  ok    $name ($got)"
    else st_wrong=$((st_wrong + 1)); echo "  WRONG $name: expected $expect, got $got"; sed 's/^/        /' "$dir.log"; fi
}

allow='^extensions/ui/'
gpui_home='^extensions/harness/'

check() {
    local root="$1" ex="$2" list raw rc=0 gp n
    list="$(mktemp)"; raw="$(mktemp)"
    (cd "$root" && find . \( -name .git -o -name target -o -name node_modules -o -name build -o -name .gradle \
        -o -path ./web/dist -o -path ./storage -o -path ./coverage-report -o -path ./.build \) -prune \
        -o -type f \( -name '*.rs' -o -name Cargo.toml -o -name Cargo.lock \) -print) | sed 's|^\./||' > "$list"
    {
        hits "$list" "$allow" '\.rs$' '(^|[^0-9A-Za-z_:])rune(_[a-z]+)?::' '^[[:space:]]*(pub[[:space:]]+)?(use|extern[[:space:]]+crate)[[:space:]]+rune(_[a-z]+)?([^0-9A-Za-z_-]|$)'
        hits "$list" "$allow" '(^|/)Cargo\.(toml|lock)$' '^[[:space:]]*rune(-[a-z]+)?[[:space:]]*=' '^name = "rune(-[a-z]+)?"$'
    } > "$raw"
    echo "check-toolkit-closure: rune (hard)"
    if judge check-toolkit-closure "$ex" "$raw"; then echo "  OK, Rune is named only inside extensions/ui"; else rc=1; fi

    gp="$( {
        hits "$list" '^$' '(^|/)Cargo\.lock$' '^name = "gpui([-_][a-z0-9]+)*"$' | cut -d: -f1
        hits "$list" "$gpui_home" '\.rs$|(^|/)Cargo\.toml$' '(^|[^0-9A-Za-z_-])gpui([-_][a-z0-9]+)*([^0-9A-Za-z_-]|$)' | cut -d: -f1
    } | sort -u)"
    n=0; [ -z "$gp" ] || n="$(printf '%s\n' "$gp" | wc -l | tr -d ' ')"
    echo "check-toolkit-closure: gpui (REPORT ONLY until F3-Z, does not fail): $n file(s) outside extensions/harness or in a lockfile"
    [ -z "$gp" ] || printf '  %s\n' $gp
    rm -f "$list" "$raw"
    return "$rc"
}

self_test() {
    mkdir -p "$base/extensions/ui/crates/a/src" "$base/extensions/web/src" "$base/extensions/harness/shell/src"
    printf 'use rune::prelude::*;\n' > "$base/extensions/ui/crates/a/src/lib.rs"
    printf '[dependencies]\nrune = { git = "x" }\n' > "$base/extensions/ui/crates/a/Cargo.toml"
    printf 'fn main() {}\n' > "$base/extensions/web/src/lib.rs"
    printf 'use gpui::App;\n' > "$base/extensions/harness/shell/src/lib.rs"
    : > "$base/ex.txt"
    case_ clean pass ':'
    case_ rune-use-outside fail "printf 'use rune::Kit;\n' >> extensions/web/src/lib.rs"
    case_ rune-path-outside fail "printf 'let k = rune_theme::Kit::new();\n' >> extensions/web/src/lib.rs"
    case_ rune-manifest-outside fail "printf '[dependencies]\nrune = \"0.1\"\n' > extensions/web/Cargo.toml"
    case_ rune-lockfile-outside fail "printf '[[package]]\nname = \"rune-kit\"\n' > Cargo.lock"
    case_ rune-word-in-prose pass "printf '// the runes:: of old\nlet prune = 1;\n' >> extensions/web/src/lib.rs"
    case_ exempt-path pass "printf 'use rune::Kit;\n' >> extensions/web/src/lib.rs; printf 'extensions/web/src/lib.rs\n' > ex.txt"
    case_ exempt-pattern pass "printf 'use rune::Kit;\n' >> extensions/web/src/lib.rs; printf 'extensions/web/src/lib.rs:rune::Kit\n' > ex.txt"
    case_ stale-exemption fail "printf 'extensions/web/src/lib.rs\n' > ex.txt"
    case_ missing-exemptions fail "rm ex.txt"
    case_ gpui-outside-reports-only pass "printf 'use gpui::App;\n' >> extensions/web/src/lib.rs"
    case_ gpui-lockfile-reports-only pass "printf '[[package]]\nname = \"gpui-kit\"\n' > Cargo.lock"
    if check "$tmp/gpui-outside-reports-only" "$tmp/gpui-outside-reports-only/ex.txt" | grep -q 'extensions/web/src/lib.rs'; then
        st_pass=$((st_pass + 1)); echo "  ok    gpui-report-names-file"
    else st_wrong=$((st_wrong + 1)); echo "  WRONG gpui-report-names-file: the report does not list the file"; fi
}

self="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
case "${1:-}" in
    --self-test)
        tmp="$(mktemp -d)"
        # Why: expand now; tmp is gone from scope by the time the EXIT trap runs.
        trap "rm -rf '$tmp'" EXIT
        base="$tmp/base"
        mkdir -p "$base"
        echo "check-toolkit-closure: self-test"
        self_test
        echo "check-toolkit-closure: self-test $st_pass passed, $st_wrong wrong"
        [ "$st_wrong" -eq 0 ]
        ;;
    '')
        root="$(cd "$(dirname "$self")/.." && pwd)"
        check "$root" "$root/scripts/toolkit-closure-exemptions.txt"
        ;;
    *) echo "usage: scripts/check-toolkit-closure.sh [--self-test]" >&2; exit 2 ;;
esac
