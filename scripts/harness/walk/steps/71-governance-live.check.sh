#!/usr/bin/env bash
# 71-governance-live.check.sh: the live denial must be governance's own rule,
# not a fault on the way to it. After the window: a deny decision of the
# secret_scan policy for the shell call recorded since the segment began, no
# decision since then that names an authz hook fault (the gateway's hook
# self-call timing out reads "authz_hook_fault"), and no hook fault in what
# the app logged during the segment.
set -euo pipefail
server="${WALK_SERVER:?the walk names its server}"
since="${WALK_SINCE:?the walk names when the segment began}"
user="${HARNESS_WALK_ADMIN:?the walk names its user}"
marks="${WALK_LOG_MARKS:-}"
case "$since" in *[!0-9TZ:-]*) echo "WALK_SINCE '$since' is not a UTC time" >&2; exit 2 ;; esac
case "$user" in *[!A-Za-z0-9_-]*) echo "HARNESS_WALK_ADMIN '$user' is not a user id" >&2; exit 2 ;; esac

# count SQL: the "n" the query answers, through the server's own CLI.
count() {
    "$server" --json infra db query "$1" 2>/dev/null | python3 -I -c '
import json, sys
text = sys.stdin.read()
rows = json.loads(text[text.index("{"):]).get("items", []) if "{" in text else []
print(int(str(rows[0].get("n", 0))) if rows else -1)'
}
faults="$(count "SELECT count(*) AS n FROM governance_decisions g WHERE g.created_at >= '$since' AND row_to_json(g)::text ILIKE '%hook_fault%'")"
denials="$(count "SELECT count(*) AS n FROM governance_decisions g WHERE g.created_at >= '$since' AND g.user_id = '$user' AND g.decision = 'deny' AND g.policy ILIKE '%secret%' AND (g.tool_name ILIKE '%shell%' OR g.tool_name ILIKE '%bash%')")"
logged=0
if [ -n "$marks" ] && [ -f "$marks" ]; then
    for log in "${WALK_DATA:?the walk names its data root}"/logs/*; do
        [ -f "$log" ] || continue
        from="$(awk -F '\t' -v p="$log" '$2 == p { print $1 }' "$marks")"
        hits="$(tail -c +"$(( ${from:-0} + 1 ))" "$log" | grep -c 'authz_hook_fault' || true)"
        logged=$((logged + ${hits:-0}))
    done
fi
echo "secret_scan denials of the shell call: $denials; hook-fault decisions: $faults; hook faults the app logged: $logged"
[ "$faults" -ge 0 ] && [ "$denials" -ge 0 ] || { echo "the governance decisions could not be read"; exit 1; }
[ "$faults" -eq 0 ] || { echo "an authz hook fault was recorded during the segment, not a clean rule denial"; exit 1; }
[ "$logged" -eq 0 ] || { echo "the app logged an authz hook fault during the segment"; exit 1; }
[ "$denials" -ge 1 ] || { echo "no secret_scan deny decision for the shell call was recorded"; exit 1; }
