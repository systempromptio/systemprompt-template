#!/usr/bin/env bash
# 80-drive.setup.sh: the segment opens the "Harness walk" folder, its nested
# folders and "Launch plan.md" with its comment thread; the seed makes them
# (or finds them) before the window starts, and this run's own "Reply
# <run>.md" with an unanswered comment, so the reply beat starts clean.
set -euo pipefail
HARNESS_SEED_ONLY="drive" HARNESS_SEED_RUN_DOCS="reply" bash "$(cd "$(dirname "$0")/../.." && pwd)/seed-destinations.sh"
