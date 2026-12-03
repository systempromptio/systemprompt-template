#!/usr/bin/env bash
# One cargo run in the headless container, when the machine has room for it.
# Waits until no other compile is running (the core round under core-r-int
# is not counted), 6 GiB of memory is available and 60 GB of disk is free,
# then runs the command from extensions/ui in the container under a 6 GiB
# cap with two jobs and no incremental state. Name one crate per run.
#   scripts/ui/slot.sh cargo check --locked -p systemprompt-ui-components --all-targets
#   SLOT_WAIT_MIN=120 scripts/ui/slot.sh cargo test --locked -p systemprompt-ui-theme
# Exit 75 when no slot opened within SLOT_WAIT_MIN minutes (default 90).
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
[ "$#" -gt 0 ] || { echo "slot: needs a command" >&2; exit 2; }
wait_min="${SLOT_WAIT_MIN:-90}"
mem_gib="${SLOT_MIN_MEM_GIB:-6}"
disk_gb="${SLOT_MIN_DISK_GB:-60}"
cap="${SLOT_MEMORY:-6g}"

others() {
    pgrep -fa '(^|/)(cargo|rustc|clippy-driver|rustdoc|cargo-nextest)( |$)' \
        | grep -v 'core-r-int' | grep -v sccache | grep -v earlyoom || true
}
mem_ok() { [ "$(awk '/MemAvailable/ {print int($2/1048576)}' /proc/meminfo)" -ge "$mem_gib" ]; }
disk_ok() { [ "$(df -BG --output=avail "$root" | tail -1 | tr -dc 0-9)" -ge "$disk_gb" ]; }

deadline=$(( $(date +%s) + wait_min * 60 ))
while :; do
    busy="$(others)"
    if [ -z "$busy" ] && mem_ok && disk_ok; then
        sleep 5
        [ -z "$(others)" ] && break
    fi
    if [ "$(date +%s)" -ge "$deadline" ]; then
        echo "slot: none in ${wait_min} min (compiles: $(printf '%s' "$busy" | grep -c . || true))" >&2
        exit 75
    fi
    sleep 20
done
echo "slot: taken $(date -u +%H:%M:%SZ): $*"
SNAP_MEMORY="$cap" CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}" \
    exec bash "$root/scripts/ui/snap-container.sh" \
    bash -c 'cd extensions/ui && exec "$@"' slot "$@"
