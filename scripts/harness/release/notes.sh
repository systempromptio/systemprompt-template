#!/usr/bin/env bash
# notes.sh: prints the release notes of one harness version, the body of its `## <version>` section in
# extensions/harness/CHANGELOG.md (the heading itself left out), for `gh release create --notes-file`.
#
# Usage:
#   scripts/harness/release/notes.sh <version> [changelog]
#
# Exits 1 when the changelog has no section for the version or the section is empty, so a release is never
# published without notes.
set -euo pipefail

[ "$#" -ge 1 ] && [ "$#" -le 2 ] || { sed -n '/^# Usage:/,/^# Exits/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//' >&2; exit 2; }
version="$1"
root="$(cd "$(dirname "$0")/../../.." && pwd)"
changelog="${2:-$root/extensions/harness/CHANGELOG.md}"
[ -f "$changelog" ] || { echo "notes.sh: no changelog at $changelog" >&2; exit 1; }

body="$(awk -v want="## $version" '
    /^## / { if (inside) exit; if ($0 == want || index($0, want " ") == 1) { inside = 1; next } }
    inside { print }
' "$changelog" | sed -e '/./,$!d')"
# Why: trailing blank lines before the next section are dropped so the release body ends on text.
body="$(printf '%s\n' "$body" | sed -e ':a' -e '/^\n*$/{$d;N;ba' -e '}')"

if [ -z "$(printf '%s' "$body" | tr -d '[:space:]')" ]; then
    echo "notes.sh: no notes for $version in $changelog" >&2
    exit 1
fi
printf '%s\n' "$body"
