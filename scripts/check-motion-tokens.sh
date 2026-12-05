#!/usr/bin/env bash
# Gate G5 (motion tokens, static half): every transition names a motion token.
# A motion token is a --sp-motion-*, --sp-duration-* or --sp-ease-* variable.
# Fails on a CSS transition or animation declaration whose duration, delay or
# easing is anything but a motion token (a literal 150ms, a bare ease, a
# foreign variable; a literal zero is allowed, it is the absence of a delay),
# the same written inside admin JavaScript (storage/files/js/admin), a
# cubic-bezier() outside the theme source, a spring,
# curve or animation constructed in Rust outside extensions/ui/crates/ui-theme,
# and an inline tween, spring or easing in Kotlin or Swift. It also holds the
# native bar's source half (05-native-feel N1, N3, N5, the Fluent bar): no
# Rust under extensions/ui names a removed motion token (morph, stagger,
# page_slide, dock_resolve, press_scale, overlay_scale, overlay_travel,
# layout.backdrop_blur), flies a shared element (.matched) or holds an
# entrance back (.enter_delay) anywhere but the kit's motion helpers (the
# connected animation and the list stagger, ui-components motion/mod.rs),
# blurs a backdrop anywhere but the kit's Acrylic material (ui-components
# surface/mod.rs), names Stagger, rolls a figure (RollingText), or draws
# keycaps (Keycaps, or keycaps() outside the palette). The proof's own
# tour rules and audit fixtures name them to refuse them and are left out.
# Durations themselves are the theme's four Fluent tokens (fast 83, normal
# 167, slow 250, emphasis 333 ms), which only ui-theme writes; every Rust
# curve or spring outside it fails above. The allowed-motion
# audit (extensions/ui/tools/motion-audit) is the other half.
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

# Why: crates/theme-decl is the theme declaration (it parses and resolves the
# theme source's curves, springs, stagger and metrics), so it is theme source.
allow='^(storage/files/css/core/(tokens|variables|page-tokens)\.css|storage/files/css/admin/01-tokens-[^/]*\.css|extensions/ui/(themes|generated|crates/ui-theme|crates/theme-decl)/)'
# Admin JavaScript: a motion declaration written into a style string, a Web
# Animations option with a literal, or an inline style assignment.
js_css_decl='(transition|animation)(-duration|-timing-function|-delay)?[[:space:]]*:[^;]*([0-9.]+m?s([^0-9A-Za-z_-]|$)|(^|[^0-9A-Za-z_-])(ease|ease-in|ease-out|ease-in-out|linear)([^0-9A-Za-z_-]|$))'
js_waapi='(^|[^0-9A-Za-z_])(duration|delay|endDelay|easing)[[:space:]]*:[[:space:]]*([0-9]|["\x27])'
js_style='\.style\.(transition|animation)[A-Za-z]*[[:space:]]*='
# Why: the proof names what it refuses, the theme declaration reads what the
# theme source still declares; the palette is where keycaps belong.
native_allow='^extensions/ui/(crates/ui-tour|tools/motion-audit|crates/theme-decl)/'
# Why: Fluent's connected animation and list stagger are the kit's helpers
# (motion::connected, motion::staggered); a view calls them, never .matched
# or .enter_delay itself.
flight_allow='^extensions/ui/crates/ui-components/src/motion/mod\.rs$'
# Why: Acrylic is on transient surfaces only (05-native-feel N5), and every
# blur goes through the kit's one material (surface::material).
glass_allow='^extensions/ui/crates/ui-components/src/surface/mod\.rs$'
keycaps_allow='^extensions/ui/(crates/ui-tour|tools/motion-audit|crates/ui-components/src/palette)/'
native_motion='((\.|::)(morph|stagger|page_slide|dock_resolve|press_scale|overlay_scale|overlay_travel)|layout\.backdrop_blur)([^0-9A-Za-z_]|$)|\.backdrop_blur\('
native_flight='\.(matched|matched_motion|matched_crop|matched_in_place|enter_delay)\('
native_types='(^|[^0-9A-Za-z_])(Stagger|RollingText|Keycaps)([^0-9A-Za-z_]|$)'
native_keycaps='(^|[^0-9A-Za-z_])keycaps\('

# css_motion_hits LIST ALLOW : path:line:declaration for every CSS transition or
# animation declaration, joined across lines up to its ';', whose timing is not
# made of motion tokens.
css_motion_hits() {
    local list="$1" allow="$2"
    grep -E '^storage/files/css/.*\.css$' "$list" | grep -Ev "$allow" | tr '\n' '\0' \
        | (cd "$root" && xargs -0 awk '
        function judge(p, ln, d,    v, n, i, t, bad) {
            v = d
            sub(/^[^:]*:/, "", v)
            gsub(/!important/, "", v)
            gsub(/var\(--sp-(motion|duration|ease)-[0-9A-Za-z-]+\)/, " ", v)
            if (v ~ /^[[:space:];}]*(none|inherit|initial|unset)[[:space:];}]*$/) return
            bad = (v ~ /var\(|cubic-bezier\(|steps\(|linear\(/)
            n = split(v, t, /[[:space:],;(){}]+/)
            for (i = 1; i <= n && !bad; i++) {
                if (t[i] ~ /^-?[0-9]*\.?[0-9]+m?s$/ && t[i] !~ /^-?0*\.?0+m?s$/) bad = 1
                if (t[i] ~ /^(ease|ease-in|ease-out|ease-in-out|linear|step-start|step-end)$/) bad = 1
            }
            if (bad) { gsub(/[[:space:]]+/, " ", d); print p ":" ln ":" d }
        }
        FNR == 1 { if (open) judge(path, start, acc); open = 0; path = FILENAME }
        {
            line = $0
            if (!open && line ~ /^[[:space:]]*(transition|animation)(-duration|-timing-function|-delay)?[[:space:]]*:/) {
                open = 1; start = FNR; acc = ""
            }
            if (open) {
                acc = acc " " line
                if (line ~ /[;}]/) { judge(path, start, acc); open = 0 }
            }
        }
        END { if (open) judge(path, start, acc) }' /dev/null) || true
}

check() {
    local root="$1" ex="$2" list raw rc=0
    list="$(mktemp)"; raw="$(mktemp)"
    list_files "$root" storage/files/css storage/files/js/admin extensions > "$list"
    {
        css_motion_hits "$list" "$allow"
        hits "$list" "$allow" '^storage/files/js/admin/.*\.js$' "$js_css_decl" "$js_waapi" "$js_style"
        hits "$list" "$allow" '^storage/files/css/.*\.css$' 'cubic-bezier\(' 'steps\([0-9]'
        hits "$list" "$allow" '^extensions/.*\.rs$' '(^|[^0-9A-Za-z_])Spring::(new|default)\(' '(^|[^0-9A-Za-z_])Animation::new\(' '\.with_animation\(' '(^|[^0-9A-Za-z_])(cubic_bezier|bezier|ease_in_out|ease_out_quint|ease_in|ease_out)\(' '(^|[^0-9A-Za-z_])pulsating_between\('
        hits "$list" "$native_allow|$glass_allow" '^extensions/ui/.*\.rs$' "$native_motion"
        hits "$list" "$native_allow|$flight_allow" '^extensions/ui/.*\.rs$' "$native_flight"
        hits "$list" "$native_allow" '^extensions/ui/.*\.rs$' "$native_types"
        hits "$list" "$keycaps_allow" '^extensions/ui/.*\.rs$' "$native_keycaps"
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
    case_ css-motion-tokens pass "printf '  transition: opacity var(--sp-duration-fast) var(--sp-ease-out);\n  animation: sp-spin var(--sp-duration-slow) var(--sp-ease-linear) infinite;\n' >> storage/files/css/a.css"
    case_ css-literal-easing fail "printf '  transition: opacity var(--sp-duration-fast) ease;\n' >> storage/files/css/a.css"
    case_ css-bare-linear fail "printf '  animation: sp-spin var(--sp-duration-slow) linear infinite;\n' >> storage/files/css/a.css"
    case_ css-multiline fail "printf '  transition:\n    color var(--sp-duration-fast) var(--sp-ease-out),\n    opacity 120ms var(--sp-ease-out);\n' >> storage/files/css/a.css"
    case_ css-multiline-clean pass "printf '  transition:\n    color var(--sp-duration-fast) var(--sp-ease-out),\n    opacity var(--sp-duration-fast) var(--sp-ease-out);\n' >> storage/files/css/a.css"
    case_ css-zero-delay pass "printf '  transition-delay: 0s;\n  transition: visibility 0s var(--sp-ease-out) var(--sp-duration-fast);\n' >> storage/files/css/a.css"
    case_ css-literal-delay fail "printf '  transition-delay: 40ms;\n' >> storage/files/css/a.css"
    case_ css-foreign-var fail "printf '  transition-duration: var(--chart-speed);\n' >> storage/files/css/a.css"
    mkdir -p "$base/storage/files/js/admin"
    case_ js-clean pass "printf 'el.classList.add(1);\n' > storage/files/js/admin/a.js"
    case_ js-style-string fail "printf '%s\n' 'const css = \".t { transition: opacity 150ms ease; }\";' > storage/files/js/admin/a.js"
    case_ js-waapi fail "printf '%s\n' 'el.animate(frames, { duration: 200 });' > storage/files/js/admin/a.js"
    case_ js-inline-style fail "printf '%s\n' 'el.style.transition = x;' > storage/files/js/admin/a.js"
    case_ css-bezier fail "printf '  --x: cubic-bezier(0.2, 0, 0, 1);\n' >> storage/files/css/a.css"
    case_ rust-spring fail "printf 'let s = Spring::new(0.3, 0.1);\n' > extensions/web/src/m.rs"
    case_ rust-animation fail "printf 'el.with_animation(\"a\", Animation::new(d), f)\n' > extensions/web/src/m.rs"
    case_ rust-token pass "printf 'el.motion(kit.motion.hover)\n' > extensions/web/src/m.rs"
    case_ rust-in-ui-theme pass "printf 'let s = Spring::new(0.3, 0.1);\n' > extensions/ui/crates/ui-theme/src/m.rs"
    mkdir -p "$base/extensions/ui/crates/ui-views/src" "$base/extensions/ui/crates/ui-components/src/palette" "$base/extensions/ui/crates/ui-tour/src"
    case_ ui-motion-token pass "printf 'el.motion(t.motion.panel)\n' > extensions/ui/crates/ui-views/src/m.rs"
    case_ ui-morph fail "printf 'el.motion(t.motion.morph)\n' > extensions/ui/crates/ui-views/src/m.rs"
    case_ ui-stagger-token fail "printf 'let d = t.motion.stagger;\n' > extensions/ui/crates/ui-views/src/m.rs"
    case_ ui-page-slide fail "printf 'let s = t.motion.page_slide;\n' > extensions/ui/crates/ui-views/src/m.rs"
    case_ ui-backdrop-blur fail "printf 'el.backdrop_blur(t.layout.backdrop_blur)\n' > extensions/ui/crates/ui-views/src/m.rs"
    case_ ui-matched fail "printf 'el.matched(\"title\")\n' > extensions/ui/crates/ui-views/src/m.rs"
    case_ ui-enter-delay fail "printf 'el.enter_delay(0.06)\n' > extensions/ui/crates/ui-views/src/m.rs"
    case_ ui-stagger-type fail "printf 'let s = Stagger::new(0.06);\n' > extensions/ui/crates/ui-views/src/m.rs"
    case_ ui-rolling-text fail "printf 'RollingText::new(\"n\", s)\n' > extensions/ui/crates/ui-views/src/m.rs"
    case_ ui-keycaps-type fail "printf 'Keycaps::new(\"Ctrl+N\")\n' > extensions/ui/crates/ui-views/src/m.rs"
    case_ ui-keycaps-in-view fail "printf 'row().child(keycaps(t, \"Ctrl+N\"))\n' > extensions/ui/crates/ui-views/src/m.rs"
    case_ ui-keycaps-in-palette pass "printf 'row().child(keycaps(t, binding))\n' > extensions/ui/crates/ui-components/src/palette/view.rs"
    mkdir -p "$base/extensions/ui/crates/ui-components/src/motion" "$base/extensions/ui/crates/ui-components/src/surface"
    case_ ui-kit-connected pass "printf 'row().matched(id).matched_motion(m)\nentrance(t, el).enter_delay(d)\n' > extensions/ui/crates/ui-components/src/motion/mod.rs"
    case_ ui-kit-acrylic pass "printf 'el.backdrop_blur(t.material.overlay_blur)\n' > extensions/ui/crates/ui-components/src/surface/mod.rs"
    case_ ui-view-acrylic fail "printf 'el.backdrop_blur(t.material.overlay_blur)\n' > extensions/ui/crates/ui-views/src/m.rs"
    case_ ui-kit-stagger-type fail "printf 'let s = Stagger::new(0.02);\n' > extensions/ui/crates/ui-components/src/motion/mod.rs"
    mkdir -p "$base/extensions/ui/crates/theme-decl/src"
    case_ theme-decl-declares-them pass "printf 'let s = theme.stagger; Stagger { step_ms };\nformat!(\"cubic-bezier({})\", c)\n' > extensions/ui/crates/theme-decl/src/m.rs"
    case_ ui-proof-names-them pass "printf 'el.matched(\"card\").enter_delay(0.1) // RollingText\n' > extensions/ui/crates/ui-tour/src/m.rs"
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