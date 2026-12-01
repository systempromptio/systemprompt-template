#!/usr/bin/env bash
# 82-drive-agent.setup.sh: the segment has the agent propose an edit to a
# document of this run's own, so an earlier run's accepted proposals never
# stand in its way; the seed makes "Proposal <run>.md" and hands its id and
# revision to the turns (@TARGET_DOCUMENT@, @TARGET_REVISION@).
set -euo pipefail
HARNESS_SEED_ONLY="drive" HARNESS_SEED_RUN_DOCS="proposal" bash "$(cd "$(dirname "$0")/../.." && pwd)/seed-destinations.sh"
grep -q '^TARGET_REVISION=' "${WALK_VARS:?the walk names its vars file}" \
    || { echo "82-drive-agent.setup.sh: the seed handed no target document" >&2; exit 1; }
