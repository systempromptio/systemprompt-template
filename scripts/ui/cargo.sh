#!/usr/bin/env bash
# Run cargo over the native UI workspace from inside extensions/ui. rustup
# picks the toolchain from the working directory, not from --manifest-path,
# so a cargo started at the repository root would build with the template's
# nightly instead of extensions/ui/rust-toolchain.toml. Run by the ui-*
# recipes and the UI workflow (Windows, macOS, Linux). Builds into
# extensions/ui/target unless CARGO_TARGET_DIR says otherwise; not under the
# build coordinator, which covers the root target/ only.
#   scripts/ui/cargo.sh resolve        cargo metadata --locked (no compile)
#   scripts/ui/cargo.sh lock           cargo update --workspace (refresh Cargo.lock)
#   scripts/ui/cargo.sh check          cargo check --workspace --all-targets --locked
#   scripts/ui/cargo.sh test           cargo test --workspace --locked
#   scripts/ui/cargo.sh clippy         cargo clippy --workspace --all-targets --locked -- -D warnings
#   scripts/ui/cargo.sh fmt-check      rustfmt --check under the template's toolchain
#   scripts/ui/cargo.sh hello [args]   run the desktop host (the live app; --scene <name> draws the hello view)
#   scripts/ui/cargo.sh snap [args]    run the desktop host with Rune's headless flags
#   scripts/ui/cargo.sh tour [args]    run harness-tour (hosts/desktop-tour): --state <id>, --list, --tour check|update|live
#   scripts/ui/cargo.sh build-tour     build harness-tour with the tour profile (scripts/ui/tour.sh runs it directly)
#   scripts/ui/cargo.sh gallery [args] run the component gallery (a window, or --scene, --tour, --list)
#   scripts/ui/cargo.sh build-gallery  build the gallery binary (scripts/ui/tour.sh runs it directly)
#   scripts/ui/cargo.sh themegen [args] run tools/themegen (generate, --check, --version)
# Anything after the verb is passed on (for clippy, before the "--").
set -euo pipefail
usage="usage: scripts/ui/cargo.sh resolve|lock|check|test|clippy|fmt-check|hello|snap|tour|build-tour|gallery|build-gallery|themegen [args]"
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root/extensions/ui"
# Why: cargo on a Windows runner is a native program and wants a drive-letter
# path; Git Bash's `pwd -W` prints one, and no other bash has the flag.
CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(pwd -W 2>/dev/null || pwd)/target}"
export CARGO_TARGET_DIR
verb="${1:?$usage}"
shift

case "$verb" in
    resolve)
        cargo metadata --locked --format-version 1 "$@" > /dev/null
        echo "ui: extensions/ui resolves against its lockfile"
        ;;
    lock) cargo update --workspace "$@" ;;
    check) cargo check --workspace --all-targets --locked "$@" ;;
    test) cargo test --workspace --locked "$@" ;;
    clippy) cargo clippy --workspace --all-targets --locked "$@" -- -D warnings ;;
    fmt-check)
        # The template's rustfmt.toml uses options only its nightly accepts.
        channel="$(sed -n 's/^channel = "\(.*\)"/\1/p' "$root/rust-toolchain.toml")"
        [ -n "$channel" ] || { echo "ui: no channel in rust-toolchain.toml" >&2; exit 1; }
        RUSTUP_TOOLCHAIN="$channel" cargo fmt --all "$@" -- --check
        ;;
    hello) cargo run --locked -p systemprompt-ui-desktop -- "$@" ;;
    snap)
        [ "$#" -gt 0 ] || set -- --snap target/snap/hello.png --tree target/snap/hello.json
        mkdir -p target/snap
        cargo run --locked -p systemprompt-ui-desktop -- "$@"
        ;;
    tour) cargo run --locked -p systemprompt-ui-desktop-tour --bin harness-tour -- "$@" ;;
    build-tour) cargo build --locked --profile tour -p systemprompt-ui-desktop-tour --bin harness-tour "$@" ;;
    gallery) cargo run --locked -p systemprompt-ui-gallery -- "$@" ;;
    build-gallery) cargo build --locked -p systemprompt-ui-gallery "$@" ;;
    themegen) cargo run --locked -p systemprompt-ui-themegen -- "$@" ;;
    *)
        echo "$usage" >&2
        exit 2
        ;;
esac
