#!/usr/bin/env bash
# No raw String/&str for a field or argument whose name is an identity core
# types (user_id, agent_id, ...): use the typed identifier. A private decode
# struct named *Row or *Output in a types.rs is the one exception (query_as!
# converts columns with From<String>, which checked ids do not implement).
# Core's lint-raw-ids.sh derives a far larger name set from core's
# identifiers crate and scans only core's tree; adopting it here is a
# follow-up once the template's remaining tool_name/server_name/trace_id
# fields are typed.
#
#   scripts/lint-raw-ids.sh [--self-test]
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib/gate.sh"

if [ "${1:-}" = --self-test ]; then
    gate_tmp
    t="$GATE_TMP/tree"
    gate_plant "$t" extensions/a/Cargo.toml '[package]'
    gate_plant "$t" extensions/a/src/lib.rs 'pub struct S { pub user_id: UserId }'
    gate_plant "$t" extensions/a/src/types.rs 'struct UserRow {' '    user_id: String,' '}'
    gate_plant "$t" extensions/a/tests/it.rs 'struct T { user_id: String }'
    gate_expect pass "typed ids, a decode row and a test" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/a/src/raw.rs 'pub fn f(agent_id: &str) {}'
    gate_expect fail "a raw &str id argument" env GATE_ROOT="$t" bash "$0"
    gate_self_test_done lint-raw-ids
fi

cd "$GATE_ROOT" || exit 2
gate_tmp
BANNED='(user_id|agent_id|task_id|tenant_id|context_id|session_id|file_id|skill_id|client_id|artifact_id|message_id|role_id|hook_id|execution_step_id|content_id|source_id)'
PATTERN="\b$BANNED\s*:\s*(Option<)?&?\s?(mut\s+)?(String|str)\b"

gate_files_under extensions src | grep -E '\.rs$' | grep -Ev '(^|/)(tests|target|\.sqlx)/' > "$GATE_TMP/files"
: > "$GATE_TMP/raw"
[ -s "$GATE_TMP/files" ] && xargs grep -HnE "$PATTERN" < "$GATE_TMP/files" > "$GATE_TMP/raw"
while IFS= read -r hit; do
    f="${hit%%:*}"
    rest="${hit#*:}"
    if [[ "$f" == */types.rs ]] && awk -v ln="${rest%%:*}" '
        NR <= ln {
            if ($0 ~ /struct[[:space:]]+[A-Za-z_][A-Za-z0-9_]*(Row|Output)([^A-Za-z0-9_]|$)/) in_struct = 1
            else if ($0 ~ /^\}/) in_struct = 0
        }
        END { exit (in_struct ? 0 : 1) }' "$f"; then
        continue
    fi
    echo "$hit"
done < "$GATE_TMP/raw" > "$GATE_TMP/hits"
gate_finish lint-raw-ids "$GATE_TMP/hits"
