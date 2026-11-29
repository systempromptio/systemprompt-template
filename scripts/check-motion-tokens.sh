#!/usr/bin/env bash
# Gate G5 (motion tokens, static half): every transition names a motion token.
# Fails on a CSS transition or animation declaration that names no
# --sp-motion-* variable, a cubic-bezier() outside the theme source, a spring,
# curve or animation constructed in Rust outside extensions/ui/crates/ui-theme,
# and an inline tween, spring or easing in Kotlin or Swift. The overshoot and
# stall audit is the other half and lands in F3-Z.
#   scripts/check-motion-tokens.sh              check the repository
#   scripts/check-motion-tokens.sh --self-test  run the gate over fixture cases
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

allow='^(storage/files/css/core/(tokens|variables|page-tokens)\.css|storage/files/css/admin/01-tokens-[^/]*\.css|extensions/ui/(themes|generated|crates/ui-theme)/)'
css_decl='^[[:space:]]*(transition|animation)(-duration|-timing-function|-delay)?[[:space:]]*:'
css_inert=':[[:space:]]*(none|inherit|initial|unset)[[:space:]]*(!important)?[[:space:]]*;?[[:space:]]*$'

check() {
    local root="$1" ex="$2" list raw rc=0
    list="$(mktemp)"; raw="$(mktemp)"
    list_files "$root" storage/files/css extensions > "$list"
    {
        hits "$list" "$allow" '^storage/files/css/.*\.css$' "$css_decl" | grep -vF 'var(--sp-motion-' | grep -Ev "$css_inert" || true
        hits "$list" "$allow" '^storage/files/css/.*\.css$' 'cubic-bezier\(' 'steps\([0-9]'
        hits "$list" "$allow" '^extensions/.*\.rs$' '(^|[^0-9A-Za-z_])Spring::(new|default)\(' '(^|[^0-9A-Za-z_])Animation::new\(' '\.with_animation\(' '(^|[^0-9A-Za-z_])(cubic_bezier|bezier|ease_in_out|ease_out_quint|ease_in|ease_out)\(' '(^|[^0-9A-Za-z_])pulsating_between\('
        hits "$list" "$allow" '^extensions/mobile/.*\.kt$' '(^|[^0-9A-Za-z_])(tween|spring|keyframes|infiniteRepeatable)\(' 'durationMillis[[:space:]]*='
        hits "$list" "$allow" '^extensions/mobile/.*\.swift$' '\.(easeIn|easeOut|easeInOut|linear|spring|interpolatingSpring|bouncy|snappy|smooth)(\(|([^0-9A-Za-z_-]|$))' 'withAnimation\(\.'
    } > "$raw"
    judge check-motion-tokens "$ex" "$raw" || rc=1
    [ "$rc" -eq 0 ] && echo "check-motion-tokens: OK, every transition names a motion token or is exempted"
    rm -f "$list" "$raw"
    return "$rc"
}

self_test() {

    mkdir -p "$base/$(dirname 'storage/files/css/a.css')" "$base/$(dirname 'storage/files/css/core/tokens.css')"
    printf '%s\n' '  transition: opacity var(--sp-motion-hover-duration) var(--sp-motion-hover-easing);' > "$base/storage/files/css/a.css"
    printf '%s\n' '  transition: opacity 150ms ease;' > "$base/storage/files/css/core/tokens.css"
    : > "$base/ex.txt"
    case_ clean pass ':'
    case_ offender fail "printf '%s\n' '  transition: opacity 150ms ease;' >> 'storage/files/css/a.css'"
    case_ exempt-path pass "printf '%s\n' '  transition: opacity 150ms ease;' >> 'storage/files/css/a.css'; printf '# why\nstorage/files/css/a.css\n' > ex.txt"
    case_ exempt-pattern pass "printf '%s\n' '  transition: opacity 150ms ease;' >> 'storage/files/css/a.css'; printf 'storage/files/css/a.css:.\n' > ex.txt"
    case_ exempt-pattern-miss fail "printf '%s\n' '  transition: opacity 150ms ease;' >> 'storage/files/css/a.css'; printf 'storage/files/css/a.css:^nothing-like-this$\n' > ex.txt"
    case_ stale-exemption fail "printf 'storage/files/css/a.css\n' > ex.txt"
    case_ missing-exemptions fail "rm ex.txt"

    mkdir -p "$base/extensions/web/src" "$base/extensions/ui/crates/ui-theme/src" "$base/extensions/mobile/android/a" "$base/extensions/mobile/ios"
    case_ css-animation fail "printf '  animation: spin 1s linear infinite;\n' >> storage/files/css/a.css"
    case_ css-duration-only fail "printf '  transition-duration: 0.2s;\n' >> storage/files/css/a.css"
    case_ css-none pass "printf '  transition: none;\n  animation: none !important;\n' >> storage/files/css/a.css"
    case_ css-bezier fail "printf '  --x: cubic-bezier(0.2, 0, 0, 1);\n' >> storage/files/css/a.css"
    case_ rust-spring fail "printf 'let s = Spring::new(0.3, 0.1);\n' > extensions/web/src/m.rs"
    case_ rust-animation fail "printf 'el.with_animation(\"a\", Animation::new(d), f)\n' > extensions/web/src/m.rs"
    case_ rust-token pass "printf 'el.motion(kit.motion.hover)\n' > extensions/web/src/m.rs"
    case_ rust-in-ui-theme pass "printf 'let s = Spring::new(0.3, 0.1);\n' > extensions/ui/crates/ui-theme/src/m.rs"
    case_ kotlin-tween fail "printf 'animateFloatAsState(1f, tween(durationMillis = 200))\n' > extensions/mobile/android/a/M.kt"
    case_ swift-ease fail "printf 'withAnimation(.easeInOut(duration: 0.2)) { }\n' > extensions/mobile/ios/M.swift"
}

self="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
case "${1:-}" in
    --self-test)
        tmp="$(mktemp -d)"
        # Why: expand now; tmp is gone from scope by the time the EXIT trap runs.
        trap "rm -rf '$tmp'" EXIT
        base="$tmp/base"
        mkdir -p "$base"
        echo "check-motion-tokens: self-test"
        self_test
        echo "check-motion-tokens: self-test $st_pass passed, $st_wrong wrong"
        [ "$st_wrong" -eq 0 ]
        ;;
    '')
        root="$(cd "$(dirname "$self")/.." && pwd)"
        check "$root" "$root/scripts/motion-tokens-exemptions.txt"
        ;;
    *) echo "usage: scripts/check-motion-tokens.sh [--self-test]" >&2; exit 2 ;;
esac
