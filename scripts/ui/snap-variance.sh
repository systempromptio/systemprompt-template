#!/usr/bin/env bash
# Render the desktop host's headless snapshot N times (default 20) and report
# variance against the first run: per run, the number of differing pixels
# (ImageMagick `compare -metric AE`), the largest channel difference in 8-bit
# steps (`-metric PAE`), and whether the element-tree JSON is byte-identical.
# Fails when any run differs in pixels or tree, or writes no PNG. Run in the
# pinned headless image (scripts/ui/snap-container.sh, the UI workflow).
#   scripts/ui/snap-variance.sh [runs] [extra snap args]
# Each set of extra args writes to its own directory under
# extensions/ui/target/snap-variance/, so several cells can be kept side by side.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
runs="${1:-20}"
[ "$#" -gt 0 ] && shift
case "$runs" in ''|*[!0-9]*) echo "snap-variance: runs must be a number" >&2; exit 2 ;; esac
command -v compare > /dev/null || { echo "snap-variance: needs ImageMagick's compare" >&2; exit 2; }
cell="$(printf '%s' "${*:-default}" | tr -c 'A-Za-z0-9.' '-')"
out="${CARGO_TARGET_DIR:-$root/extensions/ui/target}/snap-variance/$cell"
rm -rf "$out"
mkdir -p "$out"

# compare exits 1 when the images differ and prints the metric on stderr.
metric() { compare -metric "$1" "$2" "$3" null: 2>&1 || true; }

max_ae=0
max_pae=0
failed=0
i=1
echo "snap-variance: cell '${*:-default}'"
while [ "$i" -le "$runs" ]; do
    png="$out/run-$i.png"
    tree="$out/run-$i.json"
    bash "$root/scripts/ui/cargo.sh" snap --settle --snap "$png" --tree "$tree" "$@"
    [ -s "$png" ] || { echo "snap-variance: run $i wrote no PNG" >&2; exit 1; }
    [ -s "$tree" ] || { echo "snap-variance: run $i wrote no tree" >&2; exit 1; }
    if [ "$i" -gt 1 ]; then
        ae="$(metric AE "$out/run-1.png" "$png")"
        ae="${ae%% *}"
        case "$ae" in ''|*[!0-9.e+]*) echo "snap-variance: run $i: compare AE said '$ae'" >&2; exit 1 ;; esac
        ae="${ae%.*}"
        # PAE prints "absolute (normalised)"; the normalised value times 255 is
        # the difference in 8-bit steps whatever ImageMagick's quantum depth.
        pae="$(metric PAE "$out/run-1.png" "$png")"
        pae="${pae#*(}"
        pae="${pae%)*}"
        pae="$(awk -v n="$pae" 'BEGIN { if (n !~ /^[0-9.e+-]+$/) exit 1; printf "%d", n * 255 + 0.5 }')" \
            || { echo "snap-variance: run $i: compare PAE gave no number" >&2; exit 1; }
        if cmp -s "$out/run-1.json" "$tree"; then same=yes; else same=no; fi
        echo "snap-variance: run $i: $ae pixels differ, max channel delta $pae, tree identical $same"
        [ "$ae" -gt "$max_ae" ] && max_ae="$ae"
        [ "$pae" -gt "$max_pae" ] && max_pae="$pae"
        if [ "$ae" -gt 0 ] || [ "$same" = no ]; then failed=$((failed + 1)); fi
    fi
    i=$((i + 1))
done
echo "snap-variance: $runs runs, $failed differ from run 1, max $max_ae pixels, max channel delta $max_pae"
echo "snap-variance: run 1 sha256 png $(sha256sum "$out/run-1.png" | cut -d' ' -f1) tree $(sha256sum "$out/run-1.json" | cut -d' ' -f1)"
[ "$failed" -eq 0 ]
