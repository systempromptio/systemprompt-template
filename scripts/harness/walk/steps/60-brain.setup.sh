#!/usr/bin/env bash
# 60-brain.setup.sh: the Brain segment presses a proposal in the queue, so an
# open proposal must exist before its window starts; the seed makes one the
# way the brain itself does (seed-destinations.sh, HARNESS_SEED_REQUIRE_PROPOSAL)
# and fails the segment when none could be made.
set -euo pipefail
HARNESS_SEED_ONLY="brain" HARNESS_SEED_REQUIRE_PROPOSAL=1 bash "$(cd "$(dirname "$0")/../.." && pwd)/seed-destinations.sh"
