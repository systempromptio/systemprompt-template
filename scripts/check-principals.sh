#!/usr/bin/env bash
# A principal is never made up in extension code. Two shapes fail outside
# tests/ directories:
#
#   untyped-admin  `UserId::admin()`: no call site in this repository is
#                  sanctioned.
#   synthesis      `UserId::new("...")` with a string literal: a UserId comes
#                  from a validated identifier (cookie, query, JWT claim, row),
#                  never a hard-coded one. Bootstrap code under a bootstrap/
#                  directory is exempt.
#
#   scripts/check-principals.sh [--self-test]
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib/gate.sh"

if [ "${1:-}" = --self-test ]; then
    gate_tmp
    t="$GATE_TMP/tree"
    gate_plant "$t" extensions/a/src/ok.rs 'let id = UserId::new(claim.sub);'
    gate_plant "$t" extensions/a/src/bootstrap/seed.rs 'let id = UserId::new("admin");'
    gate_plant "$t" extensions/a/tests/t.rs 'let id = UserId::admin();'
    gate_expect pass "validated ids, bootstrap and tests" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/a/src/bad.rs 'let id = UserId::new("someone");'
    gate_expect fail "a literal UserId" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/a/src/bad.rs 'let id = UserId::admin();'
    gate_expect fail "UserId::admin()" env GATE_ROOT="$t" bash "$0"
    gate_self_test_done check-principals
fi

cd "$GATE_ROOT" || exit 2
hits="$(gate_files_under extensions src | grep -E '\.rs$' | grep -Ev '(^|/)(tests|target|bootstrap)/' | tr '\n' '\0' \
    | xargs -0 rg -nH --no-heading --color=never -e 'UserId::admin\(\)' -e 'UserId::new\("' 2>/dev/null)"
if [ -n "$hits" ]; then
    echo "check-principals: a principal made up in extension code (UserId::admin() or UserId::new(\"literal\")):"
    printf '%s\n' "$hits" | sed 's/^/  /'
    exit 1
fi
echo "check-principals: OK"
