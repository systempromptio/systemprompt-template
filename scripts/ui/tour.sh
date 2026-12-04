#!/usr/bin/env bash
# The gallery tour, gate G7 for the gallery: every story in
# extensions/ui/crates/ui-gallery over each scheme (light, dark) and brand
# (systemprompt, graphite). Output goes under extensions/ui/target/tour/<story-id>/.
#   scripts/ui/tour.sh               --check, then --pixels
#   scripts/ui/tour.sh --check       the tree gate: one process walks every story in Rune's
#                                    in-process runtime (no GPU, any machine), writes
#                                    <brand>-<scheme>.a11y.json and checks each story's
#                                    expect/<story-id>.expect.json and the native rules
#                                    (crates/ui-tour/src/native: no flight, stagger or
#                                    rolling figure; no keycap in a control or path in the
#                                    header; no overlapping rows, no popup outside the
#                                    window or off its opener; no fallback font; one loop
#                                    while busy and none idle or reduced; no bordered main
#                                    card or outlined button; rows and bars at most 36 pt
#                                    on a pointer, stops at least 44 on compact); exits
#                                    non-zero naming story, scheme, brand and the first
#                                    failing assertion
#   scripts/ui/tour.sh --update      rewrite the expectations from the systemprompt light
#                                    cell, then check every cell against them; read the diff
#   scripts/ui/tour.sh --pixels [ID...]  render <brand>-<scheme>.png and .json (Rune's
#                                    --snap and --tree) per cell and print each PNG's sha256.
#                                    Advisory, never compared. Needs Vulkan: run it in the
#                                    pinned image (scripts/ui/snap-container.sh)
#   scripts/ui/tour.sh --sheet       the systemprompt light and dark PNG of every story under
#                                    target/tour/sheet/, listed in sheet/index.tsv
# The desktop state tour, the same gate for screens: every state registered in
# extensions/ui/hosts/desktop-tour/src/tour/registry*.rs over scheme, brand, motion (full,
# reduced) and size class (regular, compact 390x844, wide 1440x900). Output under
# target/tour/states/. The `harness-tour` binary (hosts/desktop-tour) is built with the "tour" profile (optimised, debug
# assertions on) and walks the cells on every core, one Rune runtime per cell, so the
# whole check takes about a minute; the output does not depend on the thread count.
# Every state cell keeps the same native rules, which cannot be listed as known.
# Known failures listed in hosts/desktop-tour/tour/KNOWN.tsv are checked on their own and
# fail the run once they hold (scripts/check-tour-ledger.sh checks the list's shape).
#   scripts/ui/tour.sh --states-check [GROUP...]   check every state cell, or only the
#                                    named groups' (frame, conversation, flows, hello, pages),
#                                    against hosts/desktop-tour/tour/<group>/<id>.expect.json
#   scripts/ui/tour.sh --states-update [GROUP...]  rewrite them from the reference cell,
#                                    keeping the hand-written rules, then check every cell
#   scripts/ui/tour.sh --states-pixels [ID...]  PNG and element tree per state, brand,
#                                    scheme and size class (full motion: Rune's window tooling
#                                    has no reduced-motion flag). Advisory, needs Vulkan
#   scripts/ui/tour.sh --states-sheet   the systemprompt light and dark regular PNG of every
#                                    state under target/tour/states/sheet/
#   scripts/ui/tour.sh --pages-sheet [ID...]  every page state (group "pages": each page the
#                                    window draws, in its frame, from fixture data with no
#                                    server) in systemprompt light and dark at 1440x900 and
#                                    1000x700 under target/tour/pages/, listed in
#                                    pages/index.tsv and laid out in pages/index.html.
#                                    Advisory, needs Vulkan
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
ui="$root/extensions/ui"
out="$ui/target/tour"
cargo_sh="$root/scripts/ui/cargo.sh"
schemes="light dark"
brands="systemprompt graphite"
size="720x480"
compact="390x844"
wide="1440x900"

tree() {
    bash "$cargo_sh" gallery --tour "$1" --out "$out"
}

desktop() {
    bash "$cargo_sh" build-tour >&2
    echo "${CARGO_TARGET_DIR:-$ui/target}/tour/harness-tour"
}

# states MODE [GROUP...]: the in-process tour, on every core unless TOUR_JOBS says.
states() {
    local bin mode="$1" group args=()
    shift
    bin="$(desktop)"
    for group in "$@"; do args+=(--group "$group"); done
    [ -z "${TOUR_JOBS:-}" ] || args+=(--jobs "$TOUR_JOBS")
    (cd "$ui" && "$bin" --tour "$mode" --out "$out/states" "${args[@]}")
}

# render_state BINARY STATE BRAND SCHEME SIZE NAME DIR: one state cell.
render_state() {
    mkdir -p "$7"
    (cd "$ui" && "$1" --state "$2" --brand "$3" --theme "$4" --size "$5" --settle \
        --snap "$7/$6.png" --tree "$7/$6.json" > "$7/$6.log" 2>&1)
}

# Why: a flow whose intent follows a key press (the server's answer after a
# keyed approval) is reached only in process; a window cannot replay it.
window_ready() {
    local why
    why="$( (cd "$ui" && "$1" --state "$2" --snap /dev/null) 2>&1 >/dev/null | grep 'only the in-process tour' || true)"
    [ -z "$why" ] || { echo "ui-tour: $2 has no picture: ${why#*: }"; return 1; }
}

states_pixels() {
    local bin n=0 ids id regular brand scheme
    bin="$(desktop)"
    if [ "$#" -gt 0 ]; then ids="$*"; else ids="$("$bin" --list | cut -f1)"; fi
    for id in $ids; do
        regular="$("$bin" --list | awk -F'\t' -v id="$id" '$1 == id { print $4 }')"
        [ -n "$regular" ] || { echo "ui-tour: no state $id" >&2; exit 1; }
        if ! window_ready "$bin" "$id"; then continue; fi
        for brand in $brands; do
            for scheme in $schemes; do
                render_state "$bin" "$id" "$brand" "$scheme" "$regular" "$brand-$scheme" "$out/states/$id"
                render_state "$bin" "$id" "$brand" "$scheme" "$compact" "$brand-$scheme-compact" "$out/states/$id"
                render_state "$bin" "$id" "$brand" "$scheme" "$wide" "$brand-$scheme-wide" "$out/states/$id"
                n=$((n + 3))
            done
        done
        echo "ui-tour: $id $(cd "$out/states/$id" && sha256sum ./*.png | cut -c1-12 | tr '\n' ' ')"
    done
    echo "ui-tour: $n state PNGs (advisory) in ${out#"$root"/}/states"
}

states_sheet() {
    local bin dir="$out/states/sheet" n=0
    bin="$(desktop)"
    rm -rf "$dir"
    mkdir -p "$dir"
    printf 'state\tscheme\tpath\n' > "$dir/index.tsv"
    while IFS="$(printf '\t')" read -r id _ _ regular _; do
        window_ready "$bin" "$id" < /dev/null || continue
        for scheme in $schemes; do
            render_state "$bin" "$id" systemprompt "$scheme" "$regular" "$id-$scheme" "$dir"
            rm -f "$dir/$id-$scheme.json" "$dir/$id-$scheme.log"
            printf '%s\t%s\t%s\n' "$id" "$scheme" "$id-$scheme.png" >> "$dir/index.tsv"
            n=$((n + 1))
        done
    done < <("$bin" --list)
    echo "ui-tour: state contact sheet, $n PNGs, index ${dir#"$root"/}/index.tsv"
}

# Why: the styling review compares each page in both schemes at a large
# and a small desktop window, side by side.
page_sizes="1440x900 1000x700"

pages_sheet() {
    local bin dir="$out/pages" n=0 ids id scheme size name
    bin="$(desktop)"
    rm -rf "$dir"
    mkdir -p "$dir"
    if [ "$#" -gt 0 ]; then ids="$*"; else ids="$("$bin" --list | awk -F'\t' '$2 == "pages" { print $1 }')"; fi
    printf 'state\tscheme\tsize\tpath\n' > "$dir/index.tsv"
    {
        printf '<!doctype html>\n<meta charset="utf-8">\n<title>Page states</title>\n'
        printf '<style>figure{display:inline-block;margin:0 1em 1em 0}img{width:480px}</style>\n'
    } > "$dir/index.html"
    for id in $ids; do
        window_ready "$bin" "$id" < /dev/null || continue
        printf '<h2>%s</h2>\n' "$id" >> "$dir/index.html"
        for size in $page_sizes; do
            for scheme in $schemes; do
                name="$id-$scheme-$size"
                render_state "$bin" "$id" systemprompt "$scheme" "$size" "$name" "$dir" || true
                rm -f "$dir/$name.json"
                if [ -s "$dir/$name.png" ]; then
                    rm -f "$dir/$name.log"
                    printf '%s\t%s\t%s\t%s\n' "$id" "$scheme" "$size" "$name.png" >> "$dir/index.tsv"
                    printf '<figure><img src="%s.png" alt="%s"><figcaption>%s %s</figcaption></figure>\n' \
                        "$name" "$name" "$scheme" "$size" >> "$dir/index.html"
                    n=$((n + 1))
                else
                    echo "ui-tour: $name drew no picture; see ${dir#"$root"/}/$name.log" >&2
                fi
            done
        done
    done
    echo "ui-tour: page contact sheet, $n PNGs, index ${dir#"$root"/}/index.tsv and index.html"
}

gallery() {
    bash "$cargo_sh" build-gallery >&2
    echo "${CARGO_TARGET_DIR:-$ui/target}/debug/systemprompt-ui-gallery"
}

# render BINARY STORY BRAND SCHEME DIR: one cell, PNG and element tree; Rune's
# frame report goes to a .log beside them.
render() {
    mkdir -p "$5"
    (cd "$ui" && "$1" --scene "$2" --brand "$3" --theme "$4" --size "$size" --settle \
        --snap "$5/$3-$4.png" --tree "$5/$3-$4.json" > "$5/$3-$4.log" 2>&1)
}

pixels() {
    local bin n=0 ids
    bin="$(gallery)"
    if [ "$#" -gt 0 ]; then ids="$*"; else ids="$("$bin" --list | cut -f1)"; fi
    for id in $ids; do
        for brand in $brands; do
            for scheme in $schemes; do
                render "$bin" "$id" "$brand" "$scheme" "$out/$id"
                n=$((n + 1))
            done
        done
        echo "ui-tour: $id $(cd "$out/$id" && sha256sum ./*.png | cut -c1-12 | tr '\n' ' ')"
        light="$(sha256sum < "$out/$id/systemprompt-light.png")"
        dark="$(sha256sum < "$out/$id/systemprompt-dark.png")"
        [ "$light" != "$dark" ] || echo "ui-tour: note $id: light and dark PNGs are identical"
    done
    echo "ui-tour: $n PNGs (advisory) in ${out#"$root"/}"
}

sheet() {
    local bin dir="$out/sheet" n=0
    bin="$(gallery)"
    rm -rf "$dir"
    mkdir -p "$dir"
    printf 'story\tscheme\tpath\n' > "$dir/index.tsv"
    while IFS="$(printf '\t')" read -r id _ _; do
        name="${id//\//--}"
        for scheme in $schemes; do
            render "$bin" "$id" systemprompt "$scheme" "$dir/$name"
            mv "$dir/$name/systemprompt-$scheme.png" "$dir/$name-$scheme.png"
            printf '%s\t%s\t%s\n' "$id" "$scheme" "$name-$scheme.png" >> "$dir/index.tsv"
            n=$((n + 1))
        done
        rm -rf "${dir:?}/$name"
    done < <("$bin" --list)
    echo "ui-tour: contact sheet, $n PNGs, index ${dir#"$root"/}/index.tsv"
}

mode="${1:-all}"
[ "$#" -eq 0 ] || shift
case "$mode" in
    --check) tree check ;;
    --update) tree update ;;
    --pixels) pixels "$@" ;;
    --sheet) sheet ;;
    --states-check) states check "$@" ;;
    --states-update) states update "$@" ;;
    --states-pixels) states_pixels "$@" ;;
    --states-sheet) states_sheet ;;
    --pages-sheet) pages_sheet "$@" ;;
    all)
        tree check
        states check
        pixels
        states_pixels
        ;;
    *)
        echo "usage: scripts/ui/tour.sh [--check|--update|--pixels [ID...]|--sheet|--states-check|--states-update|--states-pixels [ID...]|--states-sheet|--pages-sheet [ID...]]" >&2
        exit 2
        ;;
esac
