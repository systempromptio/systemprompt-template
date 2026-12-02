#!/usr/bin/env bash
# Tracked prose stays where prose belongs. Ported from systemprompt-core's
# `just lint-repo-hygiene`, with this repo's sanctioned set: the product ships
# prose (services/ and storage/ skills and content, docs/, demo/, deploy/
# recipes, examples/, the pdf/ factsheets, vendored crates' READMEs, test
# fixtures, the scripts/*.txt allowlists), so those trees are allowed and
# anything else is not. The brand's tests workspace (extensions/harness/tests) and the evidence
# script are test trees like tests/: their case tables, tour lists, step lists
# and fixtures are allowed there. The font licence texts themegen copies beside
# the Android font resources ship with the fonts, so they are allowed by name.
#
# Fails on:
#   * a tracked .md/.txt/.org/.rst/.adoc/.pdf/.docx outside the sanctioned set;
#   * a status/plan/report/summary/progress/findings-named prose file anywhere —
#     working notes are never committed, whichever tree they land in;
#   * a per-package allowlist (gates/<gate>.allow) that sits beside no
#     Cargo.toml, or names no gate (scripts/core-gates.txt or scripts/<gate>.sh).
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib/gate.sh"

misplaced_allowlists() {
    local f pkg name
    gate_files_under 'gates/*.allow' '*/gates/*.allow' | while IFS= read -r f; do
        pkg="$(dirname "$(dirname "$f")")"
        name="$(basename "$f" .allow)"
        [ -f "$GATE_ROOT/$pkg/Cargo.toml" ] || echo "$f: sits beside no Cargo.toml"
        [ -f "$GATE_ROOT/scripts/$name.sh" ] || grep -Eq "^($name[[:space:]]|[^#].*[[:space:]]core:$name[[:space:]])" "$GATE_ROOT/scripts/core-gates.txt" 2>/dev/null \
            || echo "$f: no gate is named $name"
    done
}

if [ "${1:-}" = --self-test ]; then
    gate_tmp
    t="$GATE_TMP/tree"
    gate_plant "$t" scripts/core-gates.txt 'check-sqlx  core:lint-sqlx  multi  extensions'
    gate_plant "$t" scripts/check-x.sh ':'
    gate_plant "$t" a/Cargo.toml '[package]'
    gate_plant "$t" a/gates/lint-sqlx.allow 'src/'
    gate_plant "$t" a/gates/check-x.allow 'src/'
    [ -z "$(GATE_ROOT="$t" misplaced_allowlists)" ] || { echo "lint-repo-hygiene self-test: well-placed allowlists flagged" >&2; exit 1; }
    gate_plant "$t" a/src/gates/check-x.allow 'x'
    gate_plant "$t" a/gates/lint-nothing.allow 'x'
    [ "$(GATE_ROOT="$t" misplaced_allowlists | wc -l)" -eq 2 ] || { echo "lint-repo-hygiene self-test: a misplaced or unknown allowlist passed" >&2; exit 1; }
    echo "lint-repo-hygiene self-test: OK"
    exit 0
fi

cd "$GATE_ROOT"

prose='\.(md|txt|org|rst|adoc|pdf|docx)$'
sanctioned='^(docs|demo|services|storage|deploy|examples|pdf|vendor|tests)/|^extensions/harness/tests/|^scripts/harness/evidence/|^scripts/(mobile/)?[^/]+\.txt$|^extensions/ui/generated/android/raw/theme_font_[a-z_]+_ofl\.txt$|^(AGENTS|CLAUDE|SECURITY)\.md$|(^|/)(README|CHANGELOG)\.md$'
hits=$( { git ls-files | grep -E "$prose" | grep -vE "$sanctioned" || true
          git ls-files | grep -iE "(status|plan|report|summary|progress|findings)[^/]*${prose}" || true
        } | sort -u)
if [ -n "$hits" ]; then
    echo "lint-repo-hygiene: prose files outside the sanctioned set:" >&2
    printf '%s\n' "$hits" | sed 's/^/    /' >&2
    exit 1
fi
echo "lint-repo-hygiene: no stray status/plan/report docs tracked"
misplaced="$(misplaced_allowlists)"
if [ -n "$misplaced" ]; then
    echo "lint-repo-hygiene: per-package allowlists sit in <package>/gates/<gate>.allow:" >&2
    printf '%s\n' "$misplaced" | sed 's/^/    /' >&2
    exit 1
fi
echo "lint-repo-hygiene: per-package allowlists are well placed"
