#!/usr/bin/env bash
# 85-working-pane.setup.sh: the segment opens the "Harness walk" folder, its nested
# folders and "Launch plan.md" with its comment thread; the seed makes them
# (or finds them) before the window starts.
set -euo pipefail
HARNESS_SEED_ONLY="drive" bash "$(cd "$(dirname "$0")/../.." && pwd)/seed-destinations.sh"
