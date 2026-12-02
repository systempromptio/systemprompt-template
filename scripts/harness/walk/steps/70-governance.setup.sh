#!/usr/bin/env bash
# 70-governance.setup.sh: the Governance segment opens the walk's newest
# session and waits for its decisions. Decisions the seed makes under a
# session of its own are never that session's, so they are made under each
# session the walk's window last had open (the latest drive/state.json among
# the segments already captured), through the govern hook the harness calls.
set -euo pipefail
captures="${WALK_CAPTURES:?the walk names its captures folder}"
# Why: the segment presses a rule to open it in Settings, so the setup sets
# one in the user's settings file of the walk's data root (config/harness.json,
# the file Settings writes) when the file holds no rule of its own.
settings="${WALK_DATA:?the walk names its data root}/config/harness.json"
if [ ! -s "$settings" ]; then
    mkdir -p "$(dirname "$settings")"
    printf '{\n  "permission": {\n    "bash": {\n      "rm -rf *": "deny"\n    }\n  }\n}\n' >"$settings"
    echo "set a rule in $settings: bash rm -rf * is denied"
fi
# Why: a segment that ends on a page with no session (the inbox, sign-in)
# leaves no tab, so the newest state that names a session is the one read.
state=""
for candidate in $(ls -t "$captures"/*/drive/state.json 2>/dev/null); do
    if grep -q '"ses_' "$candidate"; then state="$candidate"; break; fi
done
[ -n "$state" ] || { echo "70-governance.setup.sh: no segment before this one left a drive/state.json naming a session under $captures" >&2; exit 1; }
# Why: the app reads a session's decisions under its native id, the v5 UUID
# of the local id in the device protocol's session namespace
# (systemprompt_device::protocol::names::native_session_id), as its own
# govern hook calls record them.
sessions="$(python3 -I -c '
import json, sys, uuid
space = uuid.UUID("7c1f5b6e-3a2d-4e8f-9b0c-2d6a1e4f8c73")
tabs = json.load(open(sys.argv[1], encoding="utf-8-sig")).get("tabs", [])
print(" ".join(str(uuid.uuid5(space, t)) for t in tabs if t.startswith("ses_")))' "$state")"
[ -n "$sessions" ] || { echo "70-governance.setup.sh: $state lists no open session" >&2; exit 1; }
echo "governance decisions under: $sessions (from $state)"
HARNESS_SEED_ONLY="governance" HARNESS_SEED_GOV_SESSIONS="$sessions" bash "$(cd "$(dirname "$0")/../.." && pwd)/seed-destinations.sh"
