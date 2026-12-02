#!/usr/bin/env bash
# Gate U6 (intent coverage): every variant of every intent enum the views
# export can be reached without a pointer. An intent enum is a `pub enum`
# whose name ends in `Intent` under extensions/ui/crates/ui-views/src. A
# view group registers each variant in its intent table with one of two
# calls, written on one line, and the gate reads those calls:
#   chord(GroupIntent::Variant, "Cmd+K")      a keybinding
#   palette(GroupIntent::Variant, "Open ...")  a command palette entry
# An intent enum the desktop host never names exists only on the phone's
# touch screens; its variant may instead be named by a touch row in the phone
# views (under ui-views/src/phone), the control a person presses:
#   touch(GroupIntent::Variant, "control-key")  a phone touch control
# (a touch row may wrap after its open paren, as rustfmt writes a struct
# variant's value).
# A touch row reaches nothing for an enum the desktop host names. A variant
# named by none fails, naming the enum, the variant and the file that
# declares it. Tuple and struct variants count by name.
#   scripts/check-intent-coverage.sh              check the repository
#   scripts/check-intent-coverage.sh --self-test  run the gate over fixtures
set -euo pipefail
LC_ALL=C
export LC_ALL

views="extensions/ui/crates/ui-views/src"
desktop="extensions/ui/hosts/desktop/src"

# variants ROOT: "file<TAB>Enum<TAB>Variant" for each intent enum variant.
variants() {
    local dir="$1/$views"
    [ -d "$dir" ] || return 0
    find "$dir" -name '*.rs' -type f | sort | while IFS= read -r f; do
        awk -v file="${f#"$1"/}" '
            /^[[:space:]]*pub enum [A-Za-z0-9_]*Intent[[:space:]]*(<[^>]*>)?[[:space:]]*\{/ {
                name = $0
                sub(/^[[:space:]]*pub enum /, "", name)
                sub(/[^A-Za-z0-9_].*$/, "", name)
                inside = 1; depth = 0
            }
            inside {
                line = $0
                sub(/\/\/.*$/, "", line)
                if (depth == 1 && match(line, /^[[:space:]]*[A-Z][A-Za-z0-9_]*/)) {
                    v = substr(line, RSTART, RLENGTH); gsub(/[[:space:]]/, "", v)
                    print file "\t" name "\t" v
                }
                n = split(line, ch, "")
                for (i = 1; i <= n; i++) {
                    if (ch[i] == "{") depth++
                    else if (ch[i] == "}") { depth--; if (depth == 0) inside = 0 }
                }
            }' "$f"
    done
}

# bound ROOT: "Enum::Variant" for each chord( or palette( registration. A
# registration through the enum's snake_case constructor (`DockIntent::deny`,
# a `const fn` that builds `Self::Deny { .. }`) binds the variant of that name.
bound() {
    local dir="$1/$views"
    [ -d "$dir" ] || return 0
    find "$dir" -name '*.rs' -type f -exec cat {} + | sed 's#//.*##' \
        | grep -oE '(chord|palette)\([[:space:]]*[A-Za-z0-9_]+Intent::[A-Za-z][A-Za-z0-9_]*' \
        | sed -E 's/^(chord|palette)\([[:space:]]*//' \
        | awk -F'::' '{ n = split($2, p, "_"); v = ""; for (i = 1; i <= n; i++) v = v toupper(substr(p[i], 1, 1)) substr(p[i], 2); print $1 "::" v }' \
        | sort -u || true
}

# touched ROOT: "Enum::Variant" for each touch( row in the phone views.
touched() {
    local dir="$1/$views/phone"
    [ -d "$dir" ] || return 0
    find "$dir" -name '*.rs' -type f -exec cat {} + | sed 's#//.*##' | tr '\n' ' ' \
        | grep -oE 'touch\([[:space:]]*[A-Za-z0-9_]+Intent::[A-Z][A-Za-z0-9_]*' \
        | sed -E 's/^touch\([[:space:]]*//' | sort -u || true
}

# desktop_names ROOT ENUM: whether the desktop host's source names ENUM.
desktop_names() {
    local dir="$1/$desktop"
    [ -d "$dir" ] || return 1
    grep -rqw --include='*.rs' -- "$2" "$dir"
}

check() {
    local root="$1" list keys touches n=0 bad=0 file enum variant
    list="$(variants "$root")"
    keys="$(bound "$root")"
    touches="$(touched "$root")"
    while IFS="$(printf '\t')" read -r file enum variant; do
        [ -n "$variant" ] || continue
        n=$((n + 1))
        # Why: a here-string, not a pipe: under pipefail a grep -q that exits at
        # its first match can kill the writer and fail the pipeline at random.
        if grep -qxF "$enum::$variant" <<< "$keys"; then
            continue
        fi
        if grep -qxF "$enum::$variant" <<< "$touches" && ! desktop_names "$root" "$enum"; then
            continue
        fi
        echo "check-intent-coverage: $file: $enum::$variant has no chord( or palette( entry (nor, phone-only, a touch( row)" >&2
        bad=$((bad + 1))
    done <<< "$list"
    if [ "$bad" -gt 0 ]; then
        echo "check-intent-coverage: FAILED, $bad of $n intents unreachable" >&2
        return 1
    fi
    echo "check-intent-coverage: OK, $n intents each have a binding, a palette entry or (phone only) a touch control"
}

st_pass=0
st_wrong=0
case_() {
    local name="$1" expect="$2" dir="$tmp/$1" got
    mkdir -p "$dir/$views"
    (cd "$dir/$views" && eval "$3")
    if check "$dir" > "$dir.log" 2>&1; then got=pass; else got=fail; fi
    if [ "$got" = "$expect" ]; then st_pass=$((st_pass + 1)); echo "  ok    $name ($got)"
    else st_wrong=$((st_wrong + 1)); echo "  WRONG $name: expected $expect, got $got"; sed 's/^/        /' "$dir.log"; fi
}

self_test() {
    local enum='pub enum ChatIntent {\n    Send,\n    Stop(u32),\n    Rename { title: String },\n}\n'
    local keys='    chord(ChatIntent::Send, "Enter"),\n    chord(ChatIntent::Stop, "Escape"),\n    palette(ChatIntent::Rename, "Rename session"),\n'
    case_ no-intents pass "printf 'pub const TITLE: &str = \"Sessions\";\n' > hello.rs"
    case_ all-bound pass "printf '$enum' > chat.rs; printf '$keys' > keys.rs"
    case_ unbound-intent fail "printf '$enum' > chat.rs; printf '    chord(ChatIntent::Send, \"Enter\"),\n    chord(ChatIntent::Stop, \"Escape\"),\n' > keys.rs"
    case_ comment-is-not-a-binding fail "printf '$enum' > chat.rs; printf '// palette(ChatIntent::Rename, x)\n    chord(ChatIntent::Send, \"Enter\"),\n    chord(ChatIntent::Stop, \"Escape\"),\n' > keys.rs"
    case_ other-enum-ignored pass "printf 'pub enum Tab {\n    One,\n}\n' > tabs.rs"
    case_ constructor-binds-its-variant pass "printf 'pub enum DockIntent {\n    Deny { row: u32 },\n}\n' > dock.rs; printf '    chord(DockIntent::deny, \"D\"),\n' > keys.rs"
    case_ phone-only-touch-row pass "mkdir -p phone; printf 'pub enum CardIntent {\n    Approve(String),\n}\n' > phone/card.rs; printf '    touch(CardIntent::Approve(String::new()), \"approve-\"),\n' > phone/touch.rs"
    case_ desktop-intent-touch-row-only fail "mkdir -p phone; printf '$enum' > chat.rs; printf '    chord(ChatIntent::Send, \"Enter\"),\n    chord(ChatIntent::Stop, \"Escape\"),\n' > keys.rs; printf '    touch(ChatIntent::Rename { title: String::new() }, \"rename\"),\n' > phone/touch.rs; mkdir -p \"\$dir/\$desktop\"; printf 'use views::ChatIntent;\n' > \"\$dir/\$desktop/chat.rs\""
    case_ touch-row-outside-phone-views fail "printf 'pub enum CardIntent {\n    Approve(String),\n}\n' > card.rs; printf '    touch(CardIntent::Approve(String::new()), \"approve-\"),\n' > touch.rs"
    case_ nested-enum-variants pass "printf 'pub enum NavIntent {\n    Open(Target),\n}\n' > nav.rs; printf '    palette(NavIntent::Open, \"Open\"),\n' > keys.rs"
}

case "${1:-}" in
    --self-test)
        tmp="$(mktemp -d)"
        # Why: expand now; tmp is gone from scope by the time the EXIT trap runs.
        trap "rm -rf '$tmp'" EXIT
        echo "check-intent-coverage: self-test"
        self_test
        echo "check-intent-coverage: self-test $st_pass passed, $st_wrong wrong"
        [ "$st_wrong" -eq 0 ]
        ;;
    '') check "$(cd "$(dirname "$0")/.." && pwd)" ;;
    *) echo "usage: scripts/check-intent-coverage.sh [--self-test]" >&2; exit 2 ;;
esac
