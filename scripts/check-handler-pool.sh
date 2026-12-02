#!/usr/bin/env bash
# A handler never holds the database pool: it receives the repositories its
# router's FromState (or the member's provides) built once, and SQL lives in
# those repositories (core CLAUDE.md § Rust Standards: repository
# construction). Any `PgPool` or `DbPool` named in a file under a
# `handlers/` directory of extensions/web fails, comments excepted. There is
# no allowlist: the list must end empty.
#
#   scripts/check-handler-pool.sh [--self-test]
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib/gate.sh"

if [ "${1:-}" = --self-test ]; then
    gate_tmp
    t="$GATE_TMP/tree"
    gate_plant "$t" extensions/web/admin/src/handlers/users.rs 'pub async fn list(State(repo): State<UserRepository>) {}' '// a PgPool in a comment is not a use'
    gate_expect pass "a handler taking a repository" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/web/admin/src/handlers/ssr/groups.rs 'pub async fn page(State(pool): State<Arc<PgPool>>) {}'
    gate_expect fail "a handler taking the pool" env GATE_ROOT="$t" bash "$0"
    gate_self_test_done check-handler-pool
fi

cd "$GATE_ROOT" || exit 2
hits="$(gate_files_under extensions/web | grep -E '(^|/)handlers/.*\.rs$' | grep -Ev '(^|/)(tests|target)/' \
    | while IFS= read -r f; do grep -nHE '\b(PgPool|DbPool)\b' "$f" | grep -Ev '^[^:]+:[0-9]+:[[:space:]]*//'; done)"
if [ -n "$hits" ]; then
    echo "check-handler-pool: a handler names the database pool; take the repository its router state built instead:"
    printf '%s\n' "$hits" | sed 's/^/  /'
    echo "check-handler-pool: FAILED ($(printf '%s\n' "$hits" | wc -l | tr -d ' ') hits)"
    exit 1
fi
echo "check-handler-pool: OK"
