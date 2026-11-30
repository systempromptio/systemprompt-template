#!/usr/bin/env bash
# Run cargo for the harness desktop app from inside its workspaces. rustup
# picks the toolchain from the working directory, not from --manifest-path, so
# a cargo started at the repository root would build with the template's
# nightly instead of the toolchain each workspace pins in its own
# rust-toolchain.toml. Run by the harness-* recipes and the pre-commit hook.
#
# The brand crate is two cargo workspaces: extensions/harness (brand) and
# extensions/harness/tests (sp-brand-tests, under the tests lint table). Every
# verb but build-release covers both, brand first, and both build into one
# target directory (extensions/harness/target unless CARGO_TARGET_DIR says
# otherwise), so the tests reuse brand's build. build-release builds the app
# itself, the Rune desktop host, from inside extensions/ui into
# extensions/ui/target (unless CARGO_TARGET_DIR says otherwise).
#   scripts/harness/cargo.sh resolve        cargo metadata --locked (no compile)
#   scripts/harness/cargo.sh check          cargo check --workspace --all-targets --locked
#   scripts/harness/cargo.sh test           cargo test --workspace --locked
#   scripts/harness/cargo.sh clippy         cargo clippy --workspace --all-targets --locked -- -D warnings
#   scripts/harness/cargo.sh fmt-check      rustfmt --check under the template's toolchain
#   scripts/harness/cargo.sh build-release  cargo build --release --locked -p systemprompt-ui-desktop --bin harness
#   scripts/harness/cargo.sh deny           cargo deny check (the template's deny.toml)
# Anything after the verb is passed to cargo (for clippy, before the "--").
set -euo pipefail
usage="usage: scripts/harness/cargo.sh resolve|check|test|clippy|fmt-check|build-release|deny [cargo args]"
root="$(cd "$(dirname "$0")/../.." && pwd)"
brand="$root/extensions/harness"
verb="${1:?$usage}"
shift

# Why: cargo on a Windows runner is a native program and wants a drive-letter
# path; Git Bash's `pwd -W` prints one, and no other bash has the flag.
target_in() {
    (cd "$1" && printf '%s/target' "$(pwd -W 2>/dev/null || pwd)")
}

if [ "$verb" = build-release ]; then
    ui="$root/extensions/ui"
    CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(target_in "$ui")}"
    export CARGO_TARGET_DIR
    cd "$ui"
    exec cargo build --release --locked -p systemprompt-ui-desktop --bin harness "$@"
fi

CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(target_in "$brand")}"
export CARGO_TARGET_DIR
cd "$brand"

# Run a command in the brand workspace, then in its tests workspace.
both() {
    local dir
    for dir in "$brand" "$brand/tests"; do
        echo "harness: ${dir#"$root"/}: $*"
        (cd "$dir" && "$@")
    done
}

case "$verb" in
    resolve)
        both cargo metadata --locked --format-version 1 "$@" > /dev/null
        echo "harness: extensions/harness and extensions/harness/tests resolve against their lockfiles"
        ;;
    check) both cargo check --workspace --all-targets --locked "$@" ;;
    test) both cargo test --workspace --locked "$@" ;;
    clippy) both cargo clippy --workspace --all-targets --locked "$@" -- -D warnings ;;
    fmt-check)
        # The template's rustfmt.toml uses options only its nightly accepts, so
        # formatting runs under the root toolchain file's channel.
        channel="$(sed -n 's/^channel = "\(.*\)"/\1/p' "$root/rust-toolchain.toml")"
        [ -n "$channel" ] || { echo "harness: no channel in rust-toolchain.toml" >&2; exit 1; }
        RUSTUP_TOOLCHAIN="$channel" both cargo fmt --all "$@" -- --check
        ;;
    deny) both cargo deny "$@" check ;;
    *)
        echo "$usage" >&2
        exit 2
        ;;
esac
