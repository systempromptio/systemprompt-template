#!/usr/bin/env bash
# Gate G4 (no raw metrics): sizes, spacing, radii and shadows come from tokens.
# Fails on a raw px or rem length in storage/files/css, a numeric literal in a
# layout, size or radius call in extensions/**/*.rs, a raw dp or sp in Kotlin
# or Android XML, and a numeric padding, spacing, frame or corner radius in
# Swift, outside the theme declaration and the generated token files.
#   scripts/check-raw-metrics.sh              check the repository
#   scripts/check-raw-metrics.sh --self-test  run the gate over fixture cases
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
        (cd "$root" && find "$d" \( -name .git -o -name target -o -name node_modules -o -name build -o -name admin-bundle.css \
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

allow='^(storage/files/css/core/layout\.css|storage/files/css/admin/01-layout\.css|storage/files/css/core/(tokens|variables|page-tokens)\.css|storage/files/css/admin/01-tokens-[^/]*\.css|extensions/ui/(themes|generated)/)'
css_len='(^|[^0-9A-Za-z_.#-])-?[0-9]*\.?[0-9]+(px|rem)([^0-9A-Za-z_-]|$)'
rs_call='(^|[^0-9A-Za-z_])(px|rems?|points?)\([[:space:]]*-?[0-9]'
rs_method='\.(p|px|py|pt|pb|pl|pr|m|mx|my|mt|mb|ml|mr|gap|gap_x|gap_y|w|h|size|min_w|max_w|min_h|max_h|rounded|corner_radius|border_radius|blur_radius|spread_radius|line_height|text_size)\([[:space:]]*-?[0-9]'

check() {
    local root="$1" ex="$2" list raw rc=0
    list="$(mktemp)"; raw="$(mktemp)"
    list_files "$root" storage/files/css extensions > "$list"
    {
        hits "$list" "$allow" '^storage/files/css/.*\.css$' "$css_len"
        hits "$list" "$allow" '^extensions/.*\.rs$' "$rs_call" "$rs_method"
        hits "$list" "$allow" '^extensions/mobile/.*\.kt$' '(^|[^0-9A-Za-z_])[0-9]*\.?[0-9]+\.(dp|sp)([^0-9A-Za-z_-]|$)'
        hits "$list" "$allow" '^extensions/mobile/.*\.xml$' '"-?[0-9]*\.?[0-9]+(dp|sp|px)"'
        hits "$list" "$allow" '^extensions/mobile/.*\.swift$' '(padding|spacing|cornerRadius|radius|width|height|size)(\(|:)[[:space:]]*(\.[a-z]+,[[:space:]]*)?-?[0-9]'
    } > "$raw"
    judge check-raw-metrics "$ex" "$raw" || rc=1
    [ "$rc" -eq 0 ] && echo "check-raw-metrics: OK, no raw metric outside the theme source beyond the exemptions the theme source"
    rm -f "$list" "$raw"
    return "$rc"
}

self_test() {

    mkdir -p "$base/$(dirname 'storage/files/css/a.css')" "$base/$(dirname 'storage/files/css/admin/01-tokens-scale.css')"
    printf '%s\n' '  padding: var(--sp-space-3);' > "$base/storage/files/css/a.css"
    printf '%s\n' '  padding: 12px;' > "$base/storage/files/css/admin/01-tokens-scale.css"
    : > "$base/ex.txt"
    case_ clean pass ':'
    case_ offender fail "printf '%s\n' '  padding: 12px;' >> 'storage/files/css/a.css'"
    case_ exempt-path pass "printf '%s\n' '  padding: 12px;' >> 'storage/files/css/a.css'; printf '# why\nstorage/files/css/a.css\n' > ex.txt"
    case_ exempt-pattern pass "printf '%s\n' '  padding: 12px;' >> 'storage/files/css/a.css'; printf 'storage/files/css/a.css:.\n' > ex.txt"
    case_ exempt-pattern-miss fail "printf '%s\n' '  padding: 12px;' >> 'storage/files/css/a.css'; printf 'storage/files/css/a.css:^nothing-like-this$\n' > ex.txt"
    case_ stale-exemption fail "printf 'storage/files/css/a.css\n' > ex.txt"
    case_ missing-exemptions fail "rm ex.txt"

    mkdir -p "$base/extensions/web/src" "$base/extensions/mobile/android/a" "$base/extensions/mobile/ios"
    case_ css-rem fail "printf 'a { margin: 0.5rem; }\n' >> storage/files/css/a.css"
    case_ css-radius fail "printf 'a { border-radius: 4px 0 4px 0; }\n' >> storage/files/css/a.css"
    case_ css-shadow fail "printf 'a { box-shadow: 0 1px 2px var(--sp-shadow); }\n' >> storage/files/css/a.css"
    case_ css-unitless-zero pass "printf 'a { margin: 0; line-height: 1.5; }\n' >> storage/files/css/a.css"
    case_ css-hex-not-length pass "printf 'a { color: var(--sp-a); } #px12 { }\n' >> storage/files/css/a.css"
    case_ rust-px fail "printf 'div().w(px(240.))\n' > extensions/web/src/v.rs"
    case_ rust-gap fail "printf 'div().gap(4)\n' > extensions/web/src/v.rs"
    case_ rust-token pass "printf 'div().gap(kit.space.s2).w(kit.metrics.sidebar)\n' > extensions/web/src/v.rs"
    case_ kotlin-dp fail "printf 'Modifier.padding(16.dp)\n' > extensions/mobile/android/a/V.kt"
    case_ xml-dp fail "printf '<dimen name=\"a\">16dp</dimen> <View android:padding=\"8dp\"/>\n' > extensions/mobile/android/a/v.xml"
    case_ swift-padding fail "printf 'Text(\"a\").padding(12)\n' > extensions/mobile/ios/V.swift"
    case_ swift-token pass "printf 'Text(\"a\").padding(Space.s3)\n' > extensions/mobile/ios/V.swift"
}

self="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
case "${1:-}" in
    --self-test)
        tmp="$(mktemp -d)"
        # Why: expand now; tmp is gone from scope by the time the EXIT trap runs.
        trap "rm -rf '$tmp'" EXIT
        base="$tmp/base"
        mkdir -p "$base"
        echo "check-raw-metrics: self-test"
        self_test
        echo "check-raw-metrics: self-test $st_pass passed, $st_wrong wrong"
        [ "$st_wrong" -eq 0 ]
        ;;
    '')
        root="$(cd "$(dirname "$self")/.." && pwd)"
        check "$root" "$root/scripts/raw-metrics-exemptions.txt"
        ;;
    *) echo "usage: scripts/check-raw-metrics.sh [--self-test]" >&2; exit 2 ;;
esac
