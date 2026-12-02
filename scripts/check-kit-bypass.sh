#!/usr/bin/env bash
# Native bar kit closure: a view draws a field, a type role and a control's
# fill through ui-components, never around it. In ui-views, ui-phone and the
# desktop host it fails on
#   - text-input: rune-kit's TextInput::new( (a field is
#     text_field::TextFieldProps, which draws the shell);
#   - text-area: rune-kit's TextArea::new( (a multi-line field is
#     text_field::TextAreaProps, which draws the same shell);
#   - font: .font(t.headings. / .font(t.kit.ty. / .font(k.ty. /
#     .font(kit.ty. (type is a typography role);
#   - colour: a .fill( or .border( whose argument reads t.kit.c. / k.c. /
#     kit.c. on the same line (a surface or control fill comes from its
#     component).
# Comments are ignored. Exemptions, one per line in
# scripts/kit-bypass-exemptions.txt, '#' starts a comment:
#   path:kind: reason
# Each entry allows one offending line of that kind in that file; an entry
# repeated n times allows n. More offenders than entries fail, and so do more
# entries than offenders (stale or over-counted), so the list only shrinks.
#   scripts/check-kit-bypass.sh              check the repository
#   scripts/check-kit-bypass.sh --seed       print an exemption line per offender
#   scripts/check-kit-bypass.sh --self-test  run the gate over fixture cases
set -euo pipefail
LC_ALL=C
export LC_ALL

DIRS='extensions/ui/crates/ui-views/src extensions/ui/crates/ui-phone/src extensions/ui/hosts/desktop/src'
SEED_REASON='predates the kit shell; move it onto the component'

# offenders ROOT: path<TAB>line<TAB>kind<TAB>text for every offending line.
offenders() {
    local root="$1" files
    files="$(cd "$root" && for d in $DIRS; do [ -d "$d" ] && find "$d" -name '*.rs' -type f; done | sort || true)"
    [ -n "$files" ] || return 0
    (cd "$root" && printf '%s\n' "$files" | while IFS= read -r f; do
        awk -v f="$f" '
            function report(kind) { t = $0; sub(/^[[:space:]]+/, "", t); print f "\t" NR "\t" kind "\t" t }
            # arg s: s up to the paren that closes the call it opens, or the
            # rest of the line when the call runs on past it.
            function arg(s,   k, c, depth) {
                depth = 1
                for (k = 1; k <= length(s); k++) {
                    c = substr(s, k, 1)
                    if (c == "(") depth++
                    else if (c == ")" && --depth == 0) return substr(s, 1, k - 1)
                }
                return s
            }
            # colour: the argument of a .fill( or .border( on the line names a kit colour.
            function colour(s,   rest) {
                rest = s
                while (match(rest, /[.](fill|border)[(]/)) {
                    rest = substr(rest, RSTART + RLENGTH)
                    if (arg(rest) ~ /(^|[^A-Za-z0-9_])(t[.]kit|kit|k)[.]c[.]/) return 1
                }
                return 0
            }
            {
                line = $0; sub(/\/\/.*/, "", line)
                if (line ~ /TextInput::new[(]/) report("text-input")
                if (line ~ /TextArea::new[(]/) report("text-area")
                if (line ~ /[.]font[(](t[.]headings[.]|t[.]kit[.]ty[.]|k[.]ty[.]|kit[.]ty[.])/) report("font")
                if (colour(line)) report("colour")
            }' "$f" || echo "$f: awk failed" >&2
    done)
}

# judge RAW EXEMPTIONS: reports offenders past their allowance and entries
# past their offenders; returns 1 on either.
judge() {
    local raw="$1" ex="$2" out
    [ -f "$ex" ] || { echo "check-kit-bypass: exemptions file $ex is missing" >&2; return 1; }
    out="$(awk -F '\t' -v ex="$ex" '
        BEGIN {
            while ((getline e < ex) > 0) {
                if (e ~ /^[[:space:]]*(#|$)/) continue
                i = index(e, ":"); p = substr(e, 1, i - 1); rest = substr(e, i + 1)
                j = index(rest, ":"); k = (j ? substr(rest, 1, j - 1) : rest)
                gsub(/[[:space:]]/, "", k)
                allow[p ":" k]++
            }
        }
        {
            id = $1 ":" $3; seen[id]++
            if (seen[id] > allow[id]) print "O " $1 ":" $2 ": " $3 ": " $4
        }
        END {
            for (id in allow) {
                n = seen[id] + 0
                if (allow[id] > n) print "S " id " allows " allow[id] ", found " n
            }
        }' "$raw")"
    local off stale
    off="$(printf '%s\n' "$out" | sed -n 's/^O //p')"
    stale="$(printf '%s\n' "$out" | sed -n 's/^S //p' | sort)"
    if [ -z "$off" ] && [ -z "$stale" ]; then return 0; fi
    if [ -n "$off" ]; then
        echo "check-kit-bypass: $(printf '%s\n' "$off" | wc -l | tr -d ' ') offender(s) past their exemptions; draw through ui-components:"
        printf '%s\n' "$off"
    fi
    if [ -n "$stale" ]; then
        echo "check-kit-bypass: stale or over-counted exemption(s) in scripts/kit-bypass-exemptions.txt; delete the surplus lines:"
        printf '%s\n' "$stale"
    fi
    return 1
}

check() {
    local root="$1" ex="$2" raw rc=0
    raw="$(mktemp)"
    offenders "$root" > "$raw"
    judge "$raw" "$ex" || rc=1
    [ "$rc" -eq 0 ] && echo "check-kit-bypass: OK, no view draws a field, a type role or a kit colour around ui-components beyond the exemptions"
    rm -f "$raw"
    return "$rc"
}

seed() {
    offenders "$1" | awk -F '\t' -v why="$SEED_REASON" '{ print $1 ":" $3 ": " why }'
}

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

self_test() {
    local v=extensions/ui/crates/ui-views/src p=extensions/ui/crates/ui-phone/src h=extensions/ui/hosts/desktop/src
    mkdir -p "$base/$v" "$base/$p" "$base/$h" "$base/extensions/ui/crates/ui-components/src"
    printf '%s\n' 'text("a").font(typography::body(t))' 'el.fill(text_field::fill(t))' > "$base/$v/a.rs"
    printf '%s\n' 'let i = TextInput::new(edit);' 'let a = TextArea::new(edit);' > "$base/extensions/ui/crates/ui-components/src/f.rs"
    : > "$base/ex.txt"
    case_ clean pass ':'
    case_ text-input fail "printf 'TextInput::new(edit)\n' >> $v/a.rs"
    case_ text-input-phone fail "printf 'TextInput::new(edit)\n' >> $p/b.rs"
    case_ text-input-host fail "printf 'TextInput::new(edit)\n' >> $h/c.rs"
    case_ text-area fail "printf 'TextArea::new(edit)\n' >> $v/a.rs"
    case_ text-area-host fail "printf 'TextArea::new(edit)\n' >> $h/c.rs"
    case_ heading-font fail "printf 'text(x).font(t.headings.h2)\n' >> $v/a.rs"
    case_ kit-font fail "printf 'text(x).font(k.ty.ui)\n' >> $v/a.rs"
    case_ kit-fill fail "printf 'el.fill(t.kit.c.layer_01)\n' >> $v/a.rs"
    case_ kit-border fail "printf 'el.border(t.layout.edge, kit.c.border_base)\n' >> $v/a.rs"
    case_ colour-elsewhere pass "printf 'el.fill(fill).color(k.c.text_base)\n' >> $v/a.rs"
    case_ comment-ignored pass "printf '// el.fill(k.c.layer_01) was the old fill\n' >> $v/a.rs"
    case_ exempt pass "printf 'el.fill(k.c.layer_01)\n' >> $v/a.rs; printf '# why\n$v/a.rs:colour: a reason\n' > ex.txt"
    case_ exempt-count pass "printf 'el.fill(k.c.a)\nel.fill(k.c.b)\n' >> $v/a.rs; printf '$v/a.rs:colour: r\n$v/a.rs:colour: r\n' > ex.txt"
    case_ under-count fail "printf 'el.fill(k.c.a)\nel.fill(k.c.b)\n' >> $v/a.rs; printf '$v/a.rs:colour: r\n' > ex.txt"
    case_ over-count fail "printf 'el.fill(k.c.a)\n' >> $v/a.rs; printf '$v/a.rs:colour: r\n$v/a.rs:colour: r\n' > ex.txt"
    case_ wrong-kind fail "printf 'el.fill(k.c.a)\n' >> $v/a.rs; printf '$v/a.rs:font: r\n' > ex.txt"
    case_ stale fail "printf '$v/a.rs:font: r\n' > ex.txt"
    case_ missing-exemptions fail "rm ex.txt"
}

self="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
case "${1:-}" in
    --self-test)
        tmp="$(mktemp -d)"
        # Why: expand now; tmp is gone from scope by the time the EXIT trap runs.
        trap "rm -rf '$tmp'" EXIT
        base="$tmp/base"
        mkdir -p "$base"
        echo "check-kit-bypass: self-test"
        self_test
        echo "check-kit-bypass: self-test $st_pass passed, $st_wrong wrong"
        [ "$st_wrong" -eq 0 ]
        ;;
    --seed)
        root="$(cd "$(dirname "$self")/.." && pwd)"
        seed "$root"
        ;;
    '')
        root="$(cd "$(dirname "$self")/.." && pwd)"
        check "$root" "$root/scripts/kit-bypass-exemptions.txt"
        ;;
    *) echo "usage: scripts/check-kit-bypass.sh [--self-test|--seed]" >&2; exit 2 ;;
esac
