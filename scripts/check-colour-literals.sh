#!/usr/bin/env bash
# Gate G1 (single source): a colour is declared once, in the theme source, and
# reaches every surface through generated files. Fails on a hex, rgb(), hsl(),
# oklch() or named-colour literal, or a platform colour constructor, in
# storage/files/css, extensions/**/*.rs or extensions/mobile (Kotlin, Swift,
# XML) outside the theme declaration and the generated token files.
#   scripts/check-colour-literals.sh              check the repository
#   scripts/check-colour-literals.sh --self-test  run the gate over fixture cases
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

allow='^(storage/files/css/core/(tokens|variables|page-tokens)\.css|storage/files/css/admin/01-tokens-[^/]*\.css|extensions/ui/(themes|generated)/)'
hex='#([0-9A-Fa-f]{8}|[0-9A-Fa-f]{6}|[0-9A-Fa-f]{3,4})([^0-9A-Za-z_-]|$)'
fn='(^|[^0-9A-Za-z_-])(rgba?|hsla?|oklch|oklab|lab|lch|hwb)\('
named='(^|[;{[:space:]])(color|background(-color)?|border(-[a-z]+)*|outline(-color)?|fill|stroke|caret-color|accent-color|text-decoration-color|column-rule-color)[[:space:]]*:[^;]*(^|[^0-9A-Za-z_-])(white|black|red|green|blue|yellow|orange|purple|gray|grey|silver|navy|teal|maroon|olive|lime|aqua|fuchsia|pink|brown|gold|cyan|magenta|indigo|violet)([^0-9A-Za-z_-]|$)'

check() {
    local root="$1" ex="$2" list raw rc=0
    list="$(mktemp)"; raw="$(mktemp)"
    list_files "$root" storage/files/css extensions > "$list"
    {
        hits "$list" "$allow" '^storage/files/css/.*\.css$' "$hex" "$fn" "$named"
        hits "$list" "$allow" '^extensions/.*\.rs$' "$hex" '(^|[^0-9A-Za-z_.])(rgba?|hsla?)\([[:space:]]*(0x|[0-9])' '(Rgba|Hsla)[[:space:]]*\{[[:space:]]*[a-z]:[[:space:]]*[0-9]' 'Color::(hex|rgb|rgba|hsl|hsla)\([[:space:]]*(0x|[0-9])'
        hits "$list" "$allow" '^extensions/mobile/.*\.kt$' "$hex" 'Color\([[:space:]]*0x' 'Color\.(White|Black|Red|Green|Blue|Yellow|Gray|Cyan|Magenta)([^0-9A-Za-z_-]|$)'
        hits "$list" "$allow" '^extensions/mobile/.*\.swift$' "$hex" '(UI|NS|CG)?Color\((red|white|hue|displayP3Red|srgbRed):' '(Color|UIColor)\.(white|black|red|green|blue|yellow|orange|purple|gray|pink|cyan)([^0-9A-Za-z_-]|$)'
        hits "$list" "$allow" '^extensions/mobile/.*\.xml$' "$hex"
    } > "$raw"
    judge check-colour-literals "$ex" "$raw" || rc=1
    [ "$rc" -eq 0 ] && echo "check-colour-literals: OK, no colour literal outside the theme source beyond the exemptions the theme source"
    rm -f "$list" "$raw"
    return "$rc"
}

self_test() {

    mkdir -p "$base/$(dirname 'storage/files/css/a.css')" "$base/$(dirname 'storage/files/css/core/variables.css')"
    printf '%s\n' '  color: var(--sp-text);' > "$base/storage/files/css/a.css"
    printf '%s\n' '  color: #ff0000;' > "$base/storage/files/css/core/variables.css"
    : > "$base/ex.txt"
    case_ clean pass ':'
    case_ offender fail "printf '%s\n' '  color: #ff0000;' >> 'storage/files/css/a.css'"
    case_ exempt-path pass "printf '%s\n' '  color: #ff0000;' >> 'storage/files/css/a.css'; printf '# why\nstorage/files/css/a.css\n' > ex.txt"
    case_ exempt-pattern pass "printf '%s\n' '  color: #ff0000;' >> 'storage/files/css/a.css'; printf 'storage/files/css/a.css:.\n' > ex.txt"
    case_ exempt-pattern-miss fail "printf '%s\n' '  color: #ff0000;' >> 'storage/files/css/a.css'; printf 'storage/files/css/a.css:^nothing-like-this$\n' > ex.txt"
    case_ stale-exemption fail "printf 'storage/files/css/a.css\n' > ex.txt"
    case_ missing-exemptions fail "rm ex.txt"

    mkdir -p "$base/extensions/ui/themes/x" "$base/extensions/mobile/android/a" "$base/extensions/mobile/ios" "$base/extensions/web/src"
    printf '"#112233"\n' > "$base/extensions/ui/themes/x/theme.json.rs"
    case_ css-rgb fail "printf 'a { background: rgba(0, 0, 0, 0.5); }\n' >> storage/files/css/a.css"
    case_ css-oklch fail "printf 'a { color: oklch(70%% 0.1 40); }\n' >> storage/files/css/a.css"
    case_ css-named fail "printf 'a { border: 1px solid white; }\n' >> storage/files/css/a.css"
    case_ css-named-in-word pass "printf 'a { white-space: nowrap; color: var(--sp-red-ish); }\n' >> storage/files/css/a.css"
    case_ rust-hex fail "printf 'let c = \"#a1b2c3\";\n' > extensions/web/src/c.rs"
    case_ rust-rgb fail "printf 'let c = rgb(0x112233);\n' > extensions/web/src/c.rs"
    case_ rust-method-call pass "printf 'let v = color.hsla();\nfn rgb(self) -> u32 { 0 }\n' > extensions/web/src/c.rs"
    case_ rust-color-hex fail "printf 'let c = Color::hex(0x112233);\n' > extensions/web/src/c.rs"
    case_ css-color-mix-of-tokens pass "printf 'a { color: color-mix(in oklch, var(--sp-a) 20%%, transparent); }\n' >> storage/files/css/a.css"
    case_ rust-attribute pass "printf '#[derive(Debug)]\nstruct A;\n' > extensions/web/src/c.rs"
    case_ kotlin-color fail "printf 'val c = Color(0xFF112233)\n' > extensions/mobile/android/a/C.kt"
    case_ swift-color fail "printf 'let c = Color(red: 0.1, green: 0.2, blue: 0.3)\n' > extensions/mobile/ios/C.swift"
    case_ xml-hex fail "printf '<color name=\"a\">#FF112233</color>\n' > extensions/mobile/android/a/colors.xml"
    case_ theme-dir-allowed pass "printf 'let c = \"#a1b2c3\";\n' > extensions/ui/themes/x/c.rs"
}

self="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
case "${1:-}" in
    --self-test)
        tmp="$(mktemp -d)"
        # Why: expand now; tmp is gone from scope by the time the EXIT trap runs.
        trap "rm -rf '$tmp'" EXIT
        base="$tmp/base"
        mkdir -p "$base"
        echo "check-colour-literals: self-test"
        self_test
        echo "check-colour-literals: self-test $st_pass passed, $st_wrong wrong"
        [ "$st_wrong" -eq 0 ]
        ;;
    '')
        root="$(cd "$(dirname "$self")/.." && pwd)"
        check "$root" "$root/scripts/colour-literals-exemptions.txt"
        ;;
    *) echo "usage: scripts/check-colour-literals.sh [--self-test]" >&2; exit 2 ;;
esac
