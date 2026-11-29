#!/usr/bin/env bash
# Headless tour of the native UI: every state in extensions/ui/tour-states.txt
# (Rune's --scene) over every scheme and size, written as PNG plus element
# tree JSON under extensions/ui/target/tour/<state>-<scheme>-<size>.{png,json}.
# A placeholder: one state today. Extra arguments go to every capture.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
ui="$root/extensions/ui"
out="$ui/target/tour"
schemes="dark light"
sizes="480x240 1280x800"
mkdir -p "$out"
bash "$root/scripts/ui/cargo.sh" resolve
n=0
while IFS= read -r state || [ -n "$state" ]; do
    case "$state" in ''|'#'*) continue ;; esac
    for scheme in $schemes; do
        for size in $sizes; do
            name="$state-$scheme-$size"
            echo "ui-tour: $name"
            bash "$root/scripts/ui/cargo.sh" snap --scene "$state" --theme "$scheme" --size "$size" \
                --settle --snap "$out/$name.png" --tree "$out/$name.json" "$@"
            n=$((n + 1))
        done
    done
done < "$ui/tour-states.txt"
echo "ui-tour: $n captures in ${out#"$root"/}"
