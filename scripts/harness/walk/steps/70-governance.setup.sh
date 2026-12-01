#!/usr/bin/env bash
# 70-governance.setup.sh: the Governance segment opens the walk's newest
# session and waits for its decisions. Decisions the seed makes under a
# session of its own are never that session's, so they are made under each
# session the walk's window last had open (the latest drive/state.json among
# the segments already captured), through the govern hook the harness calls.
set -euo pipefail
captures="${WALK_CAPTURES:?the walk names its captures folder}"
state="$(ls -t "$captures"/*/drive/state.json 2>/dev/null | head -n 1 || true)"
[ -n "$state" ] || { echo "70-governance.setup.sh: no segment before this one left a drive/state.json under $captures" >&2; exit 1; }
sessions="$(python3 -I -c '
import json, sys
print(" ".join(t for t in json.load(open(sys.argv[1])).get("tabs", []) if t.startswith("ses_")))' "$state")"
[ -n "$sessions" ] || { echo "70-governance.setup.sh: $state lists no open session" >&2; exit 1; }
echo "governance decisions under: $sessions (from $state)"
HARNESS_SEED_ONLY="governance" HARNESS_SEED_GOV_SESSIONS="$sessions" bash "$(cd "$(dirname "$0")/../.." && pwd)/seed-destinations.sh"
