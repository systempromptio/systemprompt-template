#!/usr/bin/env bash
# Section closure: extensions/ui/crates/ui-sections holds what every host
# shares of a section (its state, its intents, a pure reducer and one port)
# and nothing else. A section that names a host, an engine or a drawing type
# stops building for the other hosts, or starts deciding how a page looks, so
# the crate is held to what it may know:
#   dependency  its manifest's [dependencies] name only chrono, chrono-tz,
#               croner, serde, thiserror, systemprompt-ui-components and
#               systemprompt-ui-theme. Anything else (ui-views, a host crate,
#               systemprompt-engine, systemprompt-routines, systemprompt-harness,
#               systemprompt-mobile, Rune itself) fails.
#   crate       a source line names a systemprompt_* crate other than
#               systemprompt_ui_components and systemprompt_ui_theme.
#   drawing     a source line names a drawing entry point: rune_kit, a rune::
#               path other than rune::TextEdit (the state of a text field),
#               the theme's Tokens, an El, a Cx<, or a .build( / .view( call.
# The views draw a section (ui-views), and each host adapts its port
# (hosts/desktop over the harness and the engine, ui-phone over
# systemprompt-mobile). Comments and the text of string literals are ignored.
# The gate takes no exemptions.
#   scripts/check-section-closure.sh              check the repository
#   scripts/check-section-closure.sh --self-test  run the gate over fixtures
set -euo pipefail
LC_ALL=C
export LC_ALL

crate="extensions/ui/crates/ui-sections"

# offenders ROOT: path:line: rule: text for every offending line.
offenders() {
    local root="$1"
    [ -f "$root/$crate/Cargo.toml" ] || { echo "check-section-closure: no $crate/Cargo.toml" >&2; return 1; }
    (cd "$root" && awk -v f="$crate/Cargo.toml" '
        /^\[/ { deps = ($0 ~ /^\[dependencies\]/) ; next }
        deps && /^[A-Za-z0-9_-]+[[:space:]]*=/ {
            name = $0; sub(/[[:space:]]*=.*/, "", name)
            if (name !~ /^(chrono|chrono-tz|croner|serde|thiserror|systemprompt-ui-components|systemprompt-ui-theme)$/)
                print f ":" NR ": dependency: " name
        }' "$crate/Cargo.toml")
    (cd "$root" && find "$crate/src" -name '*.rs' -type f | sort | while IFS= read -r f; do
        awk -v f="$f" '
            function report(rule) { t = line; sub(/^[[:space:]]+/, "", t); print f ":" NR ": " rule ": " t }
            {
                line = $0; gsub(/"([^"\\]|\\.)*"/, "\"\"", line); sub(/\/\/.*/, "", line)
                rest = line
                while (match(rest, /systemprompt_[a-z_]+/)) {
                    name = substr(rest, RSTART, RLENGTH)
                    if (name !~ /^systemprompt_ui_(components|theme)$/) { report("crate"); break }
                    rest = substr(rest, RSTART + RLENGTH)
                }
                rest = line; drawn = 0
                while (match(rest, /rune::[A-Za-z_{*]+/)) {
                    if (substr(rest, RSTART, RLENGTH) != "rune::TextEdit") drawn = 1
                    rest = substr(rest, RSTART + RLENGTH)
                }
                if (line ~ /rune_kit|(^|[^A-Za-z0-9_])(Tokens|El)([^A-Za-z0-9_]|$)|(^|[^A-Za-z0-9_])Cx<|[.](build|view)[(]/) drawn = 1
                if (drawn) report("drawing")
            }' "$f"
    done)
}

check() {
    local root="$1" out
    out="$(offenders "$root")" || return 1
    if [ -n "$out" ]; then
        printf '%s\n' "$out"
        echo "check-section-closure: FAILED (a section is state, intents, a reducer and a port: draw in ui-views, adapt in the host)" >&2
        return 1
    fi
    echo "check-section-closure: ok"
}

self_test() {
    local tmp bad=0 got
    tmp="$(mktemp -d)"
    trap 'rm -rf "$tmp"' RETURN
    mkdir -p "$tmp/$crate/src/scheduled"
    printf '[package]\nname = "x"\n\n[dependencies]\nchrono = { workspace = true }\nsystemprompt-ui-components = { workspace = true }\n\n[dev-dependencies]\nsystemprompt-ui-tour = { workspace = true }\n' > "$tmp/$crate/Cargo.toml"
    printf '//! A section.\nuse systemprompt_ui_components::theme::rune::TextEdit;\n// systemprompt_engine is named in a comment only\npub struct S { pub field: TextEdit }\nconst WORDS: &str = "El almacén: systemprompt_engine, Tokens";\n' > "$tmp/$crate/src/lib.rs"
    check "$tmp" >/dev/null 2>&1 || { echo "self-test: a clean section was refused" >&2; bad=1; }
    expect() {
        got="$(offenders "$tmp" | grep -c ": $1: " || true)"
        [ "$got" = "$2" ] || { echo "self-test: expected $2 $1 offender(s), found $got ($3)" >&2; bad=1; }
    }
    printf 'systemprompt-routines = { workspace = true }\nrune = { workspace = true }\n' >> "$tmp/$crate/Cargo.toml"
    expect dependency 0 "entries after [dev-dependencies] are not the crate's dependencies"
    printf '[package]\nname = "x"\n\n[dependencies]\nsystemprompt-routines = { workspace = true }\nsystemprompt-ui-views = { workspace = true }\nrune = { workspace = true }\nchrono = "0.4"\n' > "$tmp/$crate/Cargo.toml"
    expect dependency 3 "an engine, the views and Rune as dependencies"
    printf '//! A reducer.\nuse systemprompt_routines::store::LocalEdit;\nuse systemprompt_ui_views::frame::SizeClass;\nuse systemprompt_mobile::RunSchedules;\nuse systemprompt_ui_theme::Motion;\n' > "$tmp/$crate/src/scheduled/reduce.rs"
    expect crate 3 "an engine crate, the views and the mobile client in a use"
    printf '//! A view in the wrong crate.\nuse systemprompt_ui_components::theme::rune::{El, col};\nuse systemprompt_ui_components::theme::Tokens;\nfn draw(t: &Tokens) -> El { button.view(t, press) }\nuse systemprompt_ui_components::theme::rune::TextEdit;\n' > "$tmp/$crate/src/scheduled/draw.rs"
    expect drawing 3 "a rune import, the tokens and a drawn element"
    if check "$tmp" >/dev/null 2>&1; then echo "self-test: an offending section passed" >&2; bad=1; fi
    [ "$bad" = 0 ] || return 1
    echo "check-section-closure: self-test ok"
}

if [ "${1:-}" = "--self-test" ]; then
    self_test
else
    check "$(cd "$(dirname "$0")/.." && pwd)"
fi
