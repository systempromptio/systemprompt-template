#!/usr/bin/env bash
# 50-notifications.setup.sh: the Notifications segment needs unread notices
# whatever earlier runs read, one of them about a session the window holds;
# the seed publishes this run's own (HARNESS_SEED_RUN), the session one about
# the newest session an earlier segment left open, or with no subject when
# none did.
set -euo pipefail
captures="${WALK_CAPTURES:?the walk names its captures folder}"
session=""
for candidate in $(ls -t "$captures"/*/drive/state.json 2>/dev/null); do
    session="$(python3 -I -c '
import json, sys
tabs = json.load(open(sys.argv[1], encoding="utf-8-sig")).get("tabs", [])
print(next((t for t in reversed(tabs) if t.startswith("ses_")), ""))' "$candidate")"
    [ -z "$session" ] || break
done
echo "the session notice is about: ${session:-nothing}"
HARNESS_SEED_ONLY="inbox" HARNESS_SEED_SESSION="$session" bash "$(cd "$(dirname "$0")/../.." && pwd)/seed-destinations.sh"
