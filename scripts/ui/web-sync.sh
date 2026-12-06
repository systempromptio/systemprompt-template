#!/usr/bin/env bash
# Bring the web repository's UI changes from extensions/ui/WEB_PARITY_REF up to
# <web-sha> into this tree as one three-way merge, limited to the parity roots
# and less the paths of scripts/web-parity-exemptions.txt.
#
#   scripts/ui/web-sync.sh <web-checkout> <web-sha>
#
# Web is private and this repository is public, so no web commit and no web
# remote ever lands here. The script fetches the one sha by path, builds two
# local commits that hold only the parity roots (web at the ref, web at
# <web-sha>, exclusions removed from both) and cherry-picks the second without
# committing: git merges with the ref as the base, rename detection on, so a
# file the template moved still takes web's change. The two commits are
# unreachable and are never pushed.
#
# It leaves the result staged, with conflicts if there are any, writes
# <web-sha> to WEB_PARITY_REF and regenerates docs/ui/web-parity.tsv. Resolve
# the conflicts (the template's names and crate split win, web's behaviour
# comes in, nothing excluded is referenced), regenerate the ledger
# (scripts/ui/web-parity-ledger.py <web-checkout> <web-sha>) until no row is
# pending, run the gates and commit as one ordinary commit.
set -euo pipefail
usage="usage: scripts/ui/web-sync.sh <web-checkout> <web-sha>"
[ "$#" -eq 2 ] || { echo "$usage" >&2; exit 2; }
checkout="$1"
target="$2"
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
roots=(extensions/ui extensions/mobile docs/ui scripts/ui scripts/mobile)
ref_file=extensions/ui/WEB_PARITY_REF
exempt=scripts/web-parity-exemptions.txt

[ -z "$(git status --porcelain --untracked-files=no)" ] || { echo "web-sync: the tree has uncommitted changes; commit them first" >&2; exit 1; }
ref="$(tr -d '[:space:]' < "$ref_file")"
git fetch --quiet --no-tags "$checkout" "$target"
new="$(git rev-parse FETCH_HEAD)"
git cat-file -e "$ref^{commit}" 2>/dev/null || git fetch --quiet --no-tags "$checkout" "$ref"
git merge-base --is-ancestor "$ref" "$new" || { echo "web-sync: $ref_file ($ref) is not an ancestor of $new" >&2; exit 1; }
[ "$ref" != "$new" ] || { echo "web-sync: already level with $new"; exit 0; }

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
grep -vE '^[[:space:]]*(#|$)' "$exempt" > "$scratch/patterns" || true

# The tree of one web commit, parity roots only, excluded paths removed.
roots_tree() {
    local commit="$1" r
    export GIT_INDEX_FILE="$scratch/index"
    rm -f "$GIT_INDEX_FILE"
    git read-tree --empty
    for r in "${roots[@]}"; do
        git cat-file -e "$commit:$r" 2>/dev/null && git read-tree --prefix="$r/" "$commit:$r"
    done
    if [ -s "$scratch/patterns" ]; then
        git ls-files | { grep -Ef "$scratch/patterns" || true; } | git update-index --force-remove --stdin
    fi
    git write-tree
    unset GIT_INDEX_FILE
}

author=(-c user.name=web-sync -c user.email=web-sync@localhost)
base="$(git "${author[@]}" commit-tree "$(roots_tree "$ref")" -m "web parity roots at $ref")"
theirs="$(git "${author[@]}" commit-tree "$(roots_tree "$new")" -p "$base" -m "web parity roots at $new")"

status=0
git -c merge.renameLimit=20000 cherry-pick --no-commit "$theirs" > "$scratch/merge.log" 2>&1 || status=$?
printf '%s\n' "$new" > "$ref_file"
git add "$ref_file"
python3 scripts/ui/web-parity-ledger.py "$checkout" "$new"
git add docs/ui/web-parity.tsv

conflicts="$(git diff --name-only --diff-filter=U | wc -l | tr -d ' ')"
echo "web-sync: $ref..$new merged into the index, $conflicts files in conflict"
if [ "$conflicts" -ne 0 ]; then
    git diff --name-only --diff-filter=U | awk -F/ '{ print ($2 == "ui" && NF > 4) ? $1 "/" $2 "/" $3 "/" $4 : $1 "/" $2 }' | sort | uniq -c | sort -rn
    echo "web-sync: list them with: git diff --name-only --diff-filter=U"
elif [ "$status" -ne 0 ]; then
    cat "$scratch/merge.log" >&2
    exit "$status"
fi
