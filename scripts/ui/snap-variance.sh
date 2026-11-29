#!/usr/bin/env bash
# Render the desktop host's headless snapshot N times (default 20) and report
# pixel variance against the first run: the number of differing pixels per
# run (ImageMagick `compare -metric AE`) and the maximum. Fails when any run
# differs, or when a run writes no PNG. Run by the UI workflow in a pinned
# container on Mesa's software rasteriser.
#   scripts/ui/snap-variance.sh [runs] [extra snap args]
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
runs="${1:-20}"
[ "$#" -gt 0 ] && shift
case "$runs" in ''|*[!0-9]*) echo "snap-variance: runs must be a number" >&2; exit 2 ;; esac
command -v compare > /dev/null || { echo "snap-variance: needs ImageMagick's compare" >&2; exit 2; }
out="$root/extensions/ui/target/snap-variance"
rm -rf "$out"
mkdir -p "$out"
max=0
failed=0
i=1
while [ "$i" -le "$runs" ]; do
    png="$out/run-$i.png"
    bash "$root/scripts/ui/cargo.sh" snap --settle --snap "$png" --tree "$out/run-$i.json" "$@"
    [ -s "$png" ] || { echo "snap-variance: run $i wrote no PNG" >&2; exit 1; }
    if [ "$i" -gt 1 ]; then
        # compare exits 1 when the images differ; the metric goes to stderr.
        ae="$(compare -metric AE "$out/run-1.png" "$png" null: 2>&1 || true)"
        ae="${ae%% *}"
        case "$ae" in ''|*[!0-9.e+]*) echo "snap-variance: run $i: compare said '$ae'" >&2; exit 1 ;; esac
        ae="${ae%.*}"
        echo "snap-variance: run $i: $ae pixels differ from run 1"
        [ "$ae" -gt "$max" ] && max="$ae"
        [ "$ae" -gt 0 ] && failed=$((failed + 1))
    fi
    i=$((i + 1))
done
echo "snap-variance: $runs runs, $failed differ from run 1, max $max pixels"
[ "$failed" -eq 0 ]
