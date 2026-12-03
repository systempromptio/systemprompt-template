#!/usr/bin/env bash
# Build the pinned headless image (extensions/ui/tools/headless/Dockerfile)
# and run a command in it over this checkout, with no GPU and no display.
# The checkout is mounted at its own path and the command runs as the calling
# user, so files it writes stay owned by that user. Cargo builds into
# extensions/ui/target/container and keeps its registry in
# extensions/ui/target/container-cargo-home, apart from host builds, whose
# toolchain and system libraries differ.
#   scripts/ui/snap-container.sh                 20-run variance, default cell
#   scripts/ui/snap-container.sh CMD [ARGS...]   any command, e.g. bash scripts/ui/snap-variance.sh 20 --theme light
# SNAP_MEMORY (e.g. 6g) caps the container's memory; unset, it has no cap.
# The image is tagged with the Dockerfile's hash, so an edit rebuilds it.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
context="$root/extensions/ui/tools/headless"
command -v docker > /dev/null || { echo "snap-container: needs docker" >&2; exit 2; }
tag="systemprompt-ui-headless:$(sha256sum "$context/Dockerfile" | cut -c1-12)"
docker image inspect "$tag" > /dev/null 2>&1 || docker build -t "$tag" "$context"
echo "snap-container: image $tag $(docker image inspect --format '{{.Id}}' "$tag")"
[ "$#" -gt 0 ] || set -- bash scripts/ui/snap-variance.sh 20
mkdir -p "$root/extensions/ui/target/container" "$root/extensions/ui/target/container-cargo-home"
limits=()
[ -z "${SNAP_MEMORY:-}" ] || limits=(--memory "$SNAP_MEMORY" --memory-swap "$SNAP_MEMORY")
docker run --rm "${limits[@]}" \
    --user "$(id -u):$(id -g)" \
    -e HOME=/tmp \
    -e CARGO_HOME="$root/extensions/ui/target/container-cargo-home" \
    -e CARGO_TARGET_DIR="$root/extensions/ui/target/container" \
    -e CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}" \
    -e CARGO_INCREMENTAL="${CARGO_INCREMENTAL:-0}" \
    -e CARGO_GC_AUTO_FREQUENCY=never \
    -v "$root:$root" -w "$root" \
    "$tag" "$@"
