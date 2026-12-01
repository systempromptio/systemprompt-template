#!/usr/bin/env bash
# refresh-manifest.sh: recomputes the sha256 and size a release-manifest.json records for its file, and the
# SHA256SUMS beside it, after a step changed the file in place (signing a Windows installer, re-zipping a notarised
# macOS bundle). The packaging scripts write the manifest first; a file changed after that would otherwise be
# published with a digest the update feed then refuses.
#
# Usage:
#   scripts/harness/release/refresh-manifest.sh <dir>/release-manifest.json
set -euo pipefail

[ "$#" -eq 1 ] || { sed -n '/^# Usage:/,/^set -euo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//' >&2; exit 2; }
manifest="$1"
dir="$(cd "$(dirname "$manifest")" && pwd)"
file="$(jq -er '.file' "$manifest")"
[ -f "$dir/$file" ] || { echo "refresh-manifest.sh: $manifest names $file, which is not in $dir" >&2; exit 1; }

sha256="$( (sha256sum "$dir/$file" 2>/dev/null || shasum -a 256 "$dir/$file") | cut -d' ' -f1)"
size="$(wc -c <"$dir/$file" | tr -d ' ')"
jq --arg sha256 "$sha256" --argjson size "$size" '.sha256 = $sha256 | .size = $size' "$manifest" >"$manifest.tmp"
mv "$manifest.tmp" "$manifest"
printf '%s  %s\n' "$sha256" "$file" >"$dir/SHA256SUMS"
echo "$file  $sha256  $size bytes"
