#!/usr/bin/env bash
# Native bar N5 (05-native-feel NF-28): every control and row draws the one
# control radius, and no secondary button draws an outline. Fails on
#   - a radius call (.radius, .rounded, .corner_radius, .clip_rounded) with a
#     numeric literal anywhere in ui-components or ui-views;
#   - a radius call in a control or row file (CONTROL_FILES) that names
#     anything but the control radius token (CONTROL_RADIUS) or the full
#     round of a dot or pill (radius_full);
#   - a .border( or .hover_border( call inside a "Secondary =>" match arm in
#     either crate;
#   - a path in CONTROL_LIST that does not exist, so a renamed or split
#     control file cannot leave the gate silently.
# Surfaces (dialogs, popovers, the palette, cards, code blocks) keep their own
# radius steps and are not control files.
#   scripts/check-control-shape.sh              check the repository
#   scripts/check-control-shape.sh --self-test  run the gate over fixture cases
set -euo pipefail
LC_ALL=C
export LC_ALL

# The native control radius token, as views and components name it: the
# `control_radius` field ui-theme sets from fixed::CONTROL_RADIUS (ext.rs).
# Should the name change, this one line follows it.
CONTROL_RADIUS='(control_radius|radius[.]control)'
ROUND='radius_full'

CRATES='extensions/ui/crates/ui-components/src extensions/ui/crates/ui-views/src'
# Controls and rows, one per line, relative to the repository root; a
# trailing / names a component's directory. Every entry must exist.
CONTROL_LIST='extensions/ui/crates/ui-components/src/button/
extensions/ui/crates/ui-components/src/icon_button/
extensions/ui/crates/ui-components/src/chip/
extensions/ui/crates/ui-components/src/list_row/
extensions/ui/crates/ui-components/src/select/
extensions/ui/crates/ui-components/src/text_field/
extensions/ui/crates/ui-components/src/tabs/
extensions/ui/crates/ui-components/src/checkbox/
extensions/ui/crates/ui-components/src/radio/
extensions/ui/crates/ui-views/src/composer/chips.rs
extensions/ui/crates/ui-views/src/composer/dock.rs
extensions/ui/crates/ui-views/src/frame/sidebar/row.rs
extensions/ui/crates/ui-views/src/frame/sidebar/new.rs
extensions/ui/crates/ui-views/src/frame/titlebar.rs
extensions/ui/crates/ui-views/src/frame/header.rs
extensions/ui/crates/ui-views/src/frame/status.rs
extensions/ui/crates/ui-views/src/frame/tabs.rs
extensions/ui/crates/ui-views/src/frame/side_tabs.rs
extensions/ui/crates/ui-views/src/home/row.rs
extensions/ui/crates/ui-views/src/pickers/row.rs
extensions/ui/crates/ui-views/src/settings/nav.rs
extensions/ui/crates/ui-views/src/settings/choice.rs
extensions/ui/crates/ui-views/src/drive/row.rs
extensions/ui/crates/ui-views/src/drive/crumbs.rs
extensions/ui/crates/ui-views/src/governance/rows.rs
extensions/ui/crates/ui-views/src/notifications/row.rs
extensions/ui/crates/ui-views/src/approvals/row.rs
extensions/ui/crates/ui-views/src/docks/queue.rs'

# control_ere: CONTROL_LIST as one ERE over a path; a file is anchored at
# its end, a directory holds everything under it.
control_ere() {
    printf '%s\n' "$CONTROL_LIST" | sed -e '/^$/d' -e 's/[.]/[.]/g' -e 's/^/^/' -e 's/\([^/]\)$/\1$/' | paste -sd'|' -
}

# missing ROOT: every CONTROL_LIST entry absent under ROOT.
missing() {
    printf '%s\n' "$CONTROL_LIST" | while IFS= read -r p; do
        if [ -n "$p" ] && [ ! -e "$1/$p" ]; then echo "$p"; fi
    done
}
# Why: bracket classes, not backslashes; awk -v expands escapes in a value.
RADIUS_CALL='[.](radius|rounded|corner_radius|clip_rounded)[(]'

check() {
    local root="$1" files out gone rc=0 CONTROL_FILES
    CONTROL_FILES="$(control_ere)"
    gone="$(missing "$root")"
    if [ -n "$gone" ]; then
        echo "check-control-shape: listed control file(s) missing; follow the rename in CONTROL_LIST:"
        printf '%s\n' "$gone"
        rc=1
    fi
    files="$(cd "$root" && for d in $CRATES; do [ -d "$d" ] && find "$d" -name '*.rs' -type f; done | sort || true)"
    [ -n "$files" ] || { echo "check-control-shape: no sources under $CRATES" >&2; return 1; }
    out="$(cd "$root" && printf '%s\n' "$files" | while IFS= read -r f; do
        awk -v f="$f" -v call="$RADIUS_CALL" -v token="$CONTROL_RADIUS" -v round="$ROUND" \
            -v control="$(printf '%s' "$f" | grep -Eq "$CONTROL_FILES" && echo 1 || echo 0)" '
            # scan s: append to buf up to the closing paren of the call; depth 0 ends it.
            function scan(s,   k, c) {
                for (k = 1; k <= length(s); k++) {
                    c = substr(s, k, 1)
                    if (c == "(") depth++
                    else if (c == ")" && --depth == 0) return 1
                    buf = buf c
                }
                buf = buf " "
                return 0
            }
            # judge a, at: every radius the argument names must be the token
            # or the full round, so a conditional between the two passes.
            function judge(a, at,   rest, w, n) {
                if (a ~ /^[[:space:]]*-?[0-9]/) { print f ":" at ": a raw radius " a; return }
                if (control != 1) return
                rest = a; n = 0
                while (match(rest, /[A-Za-z_.]*radius[A-Za-z_.]*/)) {
                    w = substr(rest, RSTART, RLENGTH); rest = substr(rest, RSTART + RLENGTH); n++
                    if (w !~ token && w !~ round) { print f ":" at ": a control reads " w " instead of the control radius"; return }
                }
                if (n == 0) print f ":" at ": a control reads " a " instead of the control radius"
            }
            {
                line = $0; sub(/\/\/.*/, "", line)
                if (open) {
                    if (scan(line)) { judge(buf, at); open = 0 }
                } else if (i = match(line, call)) {
                    buf = ""; depth = 1; at = NR
                    if (scan(substr(line, i + RLENGTH))) judge(buf, at); else open = 1
                }
                if (line ~ /Secondary[[:space:]]*=>/) { arm = 1 }
                else if (arm && line ~ /=>/) { arm = 0 }
                if (arm && line ~ /\.(hover_)?border\(/) print f ":" NR ": a secondary button draws an outline"
            }' "$f" || echo "$f: awk failed"
    done)"
    if [ -n "$out" ]; then
        echo "check-control-shape: $(printf '%s\n' "$out" | wc -l | tr -d ' ') offender(s):"
        printf '%s\n' "$out"
        rc=1
    elif [ "$rc" -eq 0 ]; then
        echo "check-control-shape: OK, every control reads the control radius and no secondary button is outlined"
    fi
    return "$rc"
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
    local b=extensions/ui/crates/ui-components/src/button v=extensions/ui/crates/ui-views/src
    # Why: the fixture tree holds two controls, so the list names those.
    CONTROL_LIST="$b/
$v/frame/sidebar/row.rs"
    mkdir -p "$base/$b" "$base/$v/frame/sidebar" "$base/extensions/ui/crates/ui-components/src/dialog"
    printf '%s\n' 'el.radius(t.layout.control_radius)' > "$base/$b/mod.rs"
    printf '%s\n' 'el.radius(k.radius.lg)' > "$base/extensions/ui/crates/ui-components/src/dialog/mod.rs"
    printf '%s\n' 'row.radius(t.layout.control_radius)' 'dot.radius(t.layout.radius_full)' > "$base/$v/frame/sidebar/row.rs"
    case_ clean pass ':'
    case_ raw-literal fail "printf 'el.radius(6.0)\n' >> $v/frame/sidebar/row.rs"
    case_ raw-literal-surface fail "printf 'el.radius(12.0)\n' >> extensions/ui/crates/ui-components/src/dialog/mod.rs"
    case_ control-other-step fail "printf 'el.radius(k.radius.md)\n' >> $v/frame/sidebar/row.rs"
    case_ control-clip fail "printf 'el.clip_rounded(t.kit.radius.sm)\n' >> $b/mod.rs"
    case_ surface-step pass "printf 'el.radius(k.radius.md)\n' >> extensions/ui/crates/ui-components/src/dialog/mod.rs"
    case_ comment-ignored pass "printf '// .radius(4.0) was the old shape\n' >> $b/mod.rs"
    case_ control-conditional pass "printf '.radius(if pressable {\n    t.layout.control_radius\n} else {\n    t.layout.radius_full\n})\n' >> $v/frame/sidebar/row.rs"
    case_ control-conditional-other fail "printf '.radius(if pressable {\n    t.layout.control_radius\n} else {\n    k.radius.md\n})\n' >> $v/frame/sidebar/row.rs"
    case_ control-variable fail "printf 'el.radius(r)\n' >> $v/frame/sidebar/row.rs"
    case_ secondary-border fail "printf 'match kind {\n    ButtonKind::Secondary => el\n        .fill(f)\n        .border(e, c.border_strong),\n    ButtonKind::Ghost => el,\n}\n' >> $b/mod.rs"
    case_ secondary-hover-border fail "printf 'match kind {\n    Secondary => el.fill(f).hover_border(c.text_base),\n}\n' >> $b/mod.rs"
    case_ missing-listed-file fail "rm $v/frame/sidebar/row.rs"
    case_ missing-listed-dir fail "rm -r $b"
    case_ unlisted-sibling pass "printf 'el.radius(k.radius.md)\n' > $v/frame/sidebar/other.rs"
    case_ listed-prefix-only fail "printf 'el.radius(k.radius.md)\n' >> $v/frame/sidebar/row.rs"
    case_ secondary-fill pass "printf 'match kind {\n    ButtonKind::Secondary => el.fill(f),\n    ButtonKind::Primary => el.border(e, c.bg_accent),\n}\n' >> $b/mod.rs"
}

self="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
case "${1:-}" in
    --self-test)
        tmp="$(mktemp -d)"
        # Why: expand now; tmp is gone from scope by the time the EXIT trap runs.
        trap "rm -rf '$tmp'" EXIT
        base="$tmp/base"
        mkdir -p "$base"
        echo "check-control-shape: self-test"
        self_test
        echo "check-control-shape: self-test $st_pass passed, $st_wrong wrong"
        [ "$st_wrong" -eq 0 ]
        ;;
    '')
        root="$(cd "$(dirname "$self")/.." && pwd)"
        check "$root"
        ;;
    *) echo "usage: scripts/check-control-shape.sh [--self-test]" >&2; exit 2 ;;
esac
