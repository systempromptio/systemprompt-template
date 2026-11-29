#!/usr/bin/env bash
# The gallery tour, gate G7 for the gallery: every story in
# extensions/ui/crates/ui-gallery over each scheme (light, dark) and brand
# (systemprompt, graphite). Output goes under extensions/ui/target/tour/<story-id>/.
#   scripts/ui/tour.sh               --check, then --pixels
#   scripts/ui/tour.sh --check       the tree gate: one process walks every story in Rune's
#                                    in-process runtime (no GPU, any machine), writes
#                                    <brand>-<scheme>.a11y.json and checks each story's
#                                    expect/<story-id>.expect.json; exits non-zero naming
#                                    story, scheme, brand and the first failing assertion
#   scripts/ui/tour.sh --update      rewrite the expectations from the systemprompt light
#                                    cell, then check every cell against them; read the diff
#   scripts/ui/tour.sh --pixels [ID...]  render <brand>-<scheme>.png and .json (Rune's
#                                    --snap and --tree) per cell and print each PNG's sha256.
#                                    Advisory, never compared. Needs Vulkan: run it in the
#                                    pinned image (scripts/ui/snap-container.sh)
#   scripts/ui/tour.sh --sheet       the systemprompt light and dark PNG of every story under
#                                    target/tour/sheet/, listed in sheet/index.tsv
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
ui="$root/extensions/ui"
out="$ui/target/tour"
cargo_sh="$root/scripts/ui/cargo.sh"
schemes="light dark"
brands="systemprompt graphite"
size="720x480"

tree() {
    bash "$cargo_sh" gallery --tour "$1" --out "$out"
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
    all)
        tree check
        pixels
        ;;
    *)
        echo "usage: scripts/ui/tour.sh [--check|--update|--pixels [ID...]|--sheet]" >&2
        exit 2
        ;;
esac
