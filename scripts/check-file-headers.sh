#!/usr/bin/env bash
# Every production source under extensions/ and src/ opens with a //! module
# head stating what the module is for. Core's check-file-headers.sh asserts
# the same head followed by core's BSL-1.1 licence lines, which this MIT
# repository does not carry, so the template keeps this one. Inner attributes
# (#![allow(...)]) may precede the head, so the first six lines are read.
#
#   scripts/check-file-headers.sh [--self-test]
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib/gate.sh"

if [ "${1:-}" = --self-test ]; then
    gate_tmp
    t="$GATE_TMP/tree"
    gate_plant "$t" extensions/a/Cargo.toml '[package]'
    gate_plant "$t" extensions/a/src/lib.rs '#![allow(clippy::x)]' '//! The a crate.'
    gate_plant "$t" extensions/a/tests/it.rs 'fn t() {}'
    gate_plant "$t" extensions/a/build.rs 'fn main() {}'
    gate_expect pass "a headed source; tests and build.rs are not judged" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/a/src/bare.rs 'pub fn f() {}'
    gate_expect fail "a source with no module head" env GATE_ROOT="$t" bash "$0"
    gate_self_test_done check-file-headers
fi

cd "$GATE_ROOT" || exit 2
gate_tmp
gate_files_under extensions src | grep -E '\.rs$' | grep -Ev '(^|/)(tests|target)/|(^|/)build\.rs$' > "$GATE_TMP/files"
: > "$GATE_TMP/hits"
[ -s "$GATE_TMP/files" ] && xargs awk '
    FNR == 1 { if (NR > 1 && !head) miss(prev); head = 0; prev = FILENAME }
    FNR <= 6 && /^\/\/!/ { head = 1 }
    END { if (NR > 0 && !head) miss(prev) }
    function miss(f) { print f ": no //! module head (write a purpose line, not a paraphrase of the items below it)" }' < "$GATE_TMP/files" > "$GATE_TMP/hits"
gate_finish check-file-headers "$GATE_TMP/hits"
