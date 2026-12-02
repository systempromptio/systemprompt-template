#!/usr/bin/env bash
# 85-working-pane.setup.sh: the segment opens the "Harness walk" folder, its nested
# folders and "Launch plan.md" with its comment thread; the seed makes them
# (or finds them) before the window starts.
set -euo pipefail
HARNESS_SEED_ONLY="drive" bash "$(cd "$(dirname "$0")/../.." && pwd)/seed-destinations.sh"
# Why: the person accepts the summary in the browser; the accepter stands in
# for them once the walk has captured the proposal in the pane.
here="$(cd "$(dirname "$0")" && pwd)"
bash "$here/82-drive-agent.accept.sh" "${WALK_CAPTURES:?}/85-working-pane/02-proposals.png" "name:Launch plan" \
    >"${WALK_CAPTURES}/85-working-pane/accept.log" 2>&1 </dev/null &
