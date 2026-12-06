#!/usr/bin/env bash
# Check the root workspace on the MSRV it declares, and that every workspace
# declares the MSRV it must (the root's, or the harness toolchain's channel).
#
# The number is READ from the manifests, never written here. A hardcoded
# toolchain in this script would silently stop matching the day someone edits
# `rust-version`, which is the failure this whole gate exists to prevent: the
# CI job used to install 1.94 and then run the nightly from `rust-toolchain.toml`,
# passing while testing nothing.
#
# `RUSTUP_TOOLCHAIN` is what outranks a `rust-toolchain.toml`; installing a
# toolchain and calling bare `cargo` does not.
set -euo pipefail

cd "$(dirname "$0")/.."

read_msrv() {
    # rust-version from the [workspace.package] or [package] table.
    grep -m1 '^rust-version = ' "$1" | sed 's/.*"\(.*\)".*/\1/'
}

root_msrv=$(read_msrv Cargo.toml)

if [ -z "$root_msrv" ]; then
    echo "error: no rust-version in Cargo.toml" >&2
    exit 1
fi
# Why: the desktop app's brand crate is a separate workspace with its own
# toolchain file (extensions/harness/rust-toolchain.toml), the stable channel
# the UI workspace that depends on it builds with. Its declared MSRV must
# match the channel that file pins, not the root's.
harness_msrv=$(read_msrv extensions/harness/Cargo.toml)
harness_channel=$(grep -m1 '^channel = ' extensions/harness/rust-toolchain.toml | sed 's/.*"\(.*\)".*/\1/')
case "$harness_channel" in
    "${harness_msrv:-none}" | "${harness_msrv:-none}."*) ;;
    *)
        echo "error: the brand workspace's MSRV and its toolchain file disagree:" >&2
        echo "  extensions/harness/Cargo.toml rust-version: ${harness_msrv:-none}" >&2
        echo "  extensions/harness/rust-toolchain.toml:     ${harness_channel:-none}" >&2
        exit 1
        ;;
esac
# Why: the phone binding library and the tests workspace build with the root
# toolchain file, so each declares the root's MSRV. Only the number is
# compared: the binding crate builds for the phone targets in the Mobile
# workflow, and the tests compile in the test tier.
for manifest in extensions/mobile/core/Cargo.toml tests/Cargo.toml; do
    msrv=$(read_msrv "$manifest")
    if [ "$root_msrv" != "$msrv" ]; then
        echo "error: $manifest declares MSRV ${msrv:-none}; it must be the root's $root_msrv" >&2
        exit 1
    fi
done

# Why: one clippy.toml serves the root (rust-version 1.96) and the UI and
# harness workspaces (1.99) that find it by walking up; an msrv there would
# override every package's rust-version with one number. Clippy reads each
# package's own rust-version when clippy.toml names none.
if grep -q '^msrv = ' clippy.toml; then
    echo "error: clippy.toml sets msrv; remove it so clippy reads each package's rust-version" >&2
    exit 1
fi

toolchain="${root_msrv}.0"
if ! rustup toolchain list | grep "^${toolchain}" >/dev/null; then
    echo "error: toolchain $toolchain missing — run: rustup toolchain install $toolchain" >&2
    exit 1
fi

# Why: assert the toolchain actually in use, not the one we asked for. This is
# the half that catches a `rust-toolchain.toml` override reinstating itself.
actual=$(RUSTUP_TOOLCHAIN="$toolchain" cargo --version)
case "$actual" in
    "cargo ${root_msrv}."*) ;;
    *)
        echo "error: expected cargo $root_msrv, got: $actual" >&2
        exit 1
        ;;
esac

echo "MSRV $root_msrv — checking the root workspace with $actual"
# Why: the root package refuses to compile without one flavour feature
# (src/lib.rs compile_error!), so it is checked with a flavour and the other
# members with their own defaults.
flavour_features="$(python3 scripts/flavour.py features "${FLAVOUR:-full}")"
RUSTUP_TOOLCHAIN="$toolchain" SQLX_OFFLINE=true \
    cargo check --workspace --exclude systemprompt-template --quiet
RUSTUP_TOOLCHAIN="$toolchain" SQLX_OFFLINE=true \
    cargo check -p systemprompt-template --no-default-features --features "$flavour_features" --quiet
echo "MSRV OK on $root_msrv."
