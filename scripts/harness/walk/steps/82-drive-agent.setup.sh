#!/usr/bin/env bash
# 82-drive-agent.setup.sh: the segment has the agent propose an edit to a
# document of this run's own, so an earlier run's accepted proposals never
# stand in its way; the seed makes "Proposal <run>.md" and hands its id and
# revision to the turns (@TARGET_DOCUMENT@, @TARGET_REVISION@). It then
# starts the person's accept in the background (82-drive-agent.accept.sh).
set -euo pipefail
HARNESS_SEED_ONLY="drive" HARNESS_SEED_RUN_DOCS="proposal" bash "$(cd "$(dirname "$0")/../.." && pwd)/seed-destinations.sh"
grep -q '^TARGET_REVISION=' "${WALK_VARS:?the walk names its vars file}" \
    || { echo "82-drive-agent.setup.sh: the seed handed no target document" >&2; exit 1; }
# Why: the person accepts the proposal in the browser; the accepter stands in
# for them once the walk has captured the proposal in the pane.
target="$(sed -n 's/^TARGET_DOCUMENT=//p' "$WALK_VARS")"
here="$(cd "$(dirname "$0")" && pwd)"
bash "$here/82-drive-agent.accept.sh" "${WALK_CAPTURES:?}/82-drive-agent/03-proposal.png" "$target" \
    >"${WALK_CAPTURES}/82-drive-agent/accept.log" 2>&1 </dev/null &
