#!/usr/bin/env bash
# Add the Rust targets the phone's native code is built for, as
# extensions/mobile/shared/toolchain.env pins them, to both toolchains that
# build it: the template's rust-toolchain.toml (the binding library,
# extensions/mobile/core) and, for Android, the UI workspace's
# extensions/ui/rust-toolchain.toml (the Rune host, extensions/ui/hosts/android).
#   rust-targets.sh android|ios
# Run by `just mobile-rust-targets` and by the Mobile workflow's Linux job.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
source "$root/extensions/mobile/shared/env.sh"
case "${1:-}" in
    android) targets="$MOBILE_RUST_TARGETS_ANDROID" ;;
    ios) targets="$MOBILE_RUST_TARGETS_IOS" ;;
    *)
        echo "usage: rust-targets.sh android|ios" >&2
        exit 2
        ;;
esac
# Why: run from each workspace, so rustup adds them to that workspace's pinned
# toolchain and not to whichever one is the machine's default.
cd "$root"
# shellcheck disable=SC2046
rustup target add $(printf '%s' "$targets" | tr ',' ' ')
if [ "$1" = android ]; then
    cd "$root/extensions/ui"
    # shellcheck disable=SC2046
    rustup target add $(printf '%s' "$targets" | tr ',' ' ')
fi
