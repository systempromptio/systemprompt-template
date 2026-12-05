#!/usr/bin/env bash
# Runs one cargo verb over every workspace in scripts/workspaces.txt (or the
# ones named), each from inside its directory so rustup picks the toolchain
# file there, and reports every failure after running them all.
#
#   scripts/workspace.sh fmt-check|clippy|doc|deny|deny-fetch|audit|machete [WS...]
#
# WORKSPACES_EXCLUDE (space-separated directories) drops workspaces another
# workflow covers. The root package compiles only with one flavour feature, so
# the root runs under FLAVOUR (default full) into target/flavour-<flavour>.
# Formatting runs under the root toolchain file's channel: rustfmt.toml uses
# options only that nightly accepts.
set -uo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
verb="${1:?usage: scripts/workspace.sh fmt-check|clippy|doc|deny|deny-fetch|audit|machete [WS...]}"
shift
channel="$(sed -n 's/^channel = "\(.*\)"/\1/p' "$root/rust-toolchain.toml")"
flavour="${FLAVOUR:-full}"
export SQLX_OFFLINE=true

if [ "$#" -eq 0 ]; then
    mapfile -t all < <(grep -vE '^[[:space:]]*(#|$)' "$root/scripts/workspaces.txt")
    set --
    for ws in "${all[@]}"; do
        case " ${WORKSPACES_EXCLUDE:-} " in *" $ws "*) echo "==> $verb: $ws (excluded)"; continue ;; esac
        set -- "$@" "$ws"
    done
fi

target_of() {
    case "$1" in
        .) printf '%s/target/flavour-%s' "$root" "$flavour" ;;
        tests) printf '%s/tests/target' "$root" ;;
        extensions/harness/tests) printf '%s/extensions/harness/target' "$root" ;;
        *) printf '%s/%s/target' "$root" "$1" ;;
    esac
}

run_root() {
    local features
    features="$(python3 "$root/scripts/flavour.py" features "$flavour")" || return 1
    case "$verb" in
        clippy) cargo clippy -p systemprompt-template --all-targets --keep-going --locked --no-default-features --features "$features" -- -D warnings ;;
        doc)
            RUSTDOCFLAGS="-D warnings" cargo doc --workspace --exclude systemprompt-template --no-deps --locked &&
                RUSTDOCFLAGS="-D warnings" cargo doc -p systemprompt-template --no-default-features --features "$features" --no-deps --locked
            ;;
    esac
}

run() {
    local ws="$1"
    case "$verb" in
        fmt-check) (cd "$root/$ws" && RUSTUP_TOOLCHAIN="$channel" cargo fmt --all -- --check) ;;
        deny) cargo deny --manifest-path "$root/$ws/Cargo.toml" ${DENY_OFFLINE:+--offline} check ${DENY_OFFLINE:+--disable-fetch} ;;
        deny-fetch) cargo deny --manifest-path "$root/$ws/Cargo.toml" fetch ;;
        audit) cargo audit --file "$root/$ws/Cargo.lock" ;;
        machete) (cd "$root/$ws" && cargo machete) ;;
        clippy|doc)
            (
                cd "$root/$ws" || exit 1
                export CARGO_TARGET_DIR="$(target_of "$ws")"
                if [ "$ws" = . ]; then
                    run_root
                elif [ "$verb" = clippy ]; then
                    cargo clippy --workspace --all-targets --keep-going --locked -- -D warnings
                else
                    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
                fi
            )
            ;;
        *) echo "workspace: unknown verb $verb" >&2; return 2 ;;
    esac
}

failed=()
for ws in "$@"; do
    echo "==> $verb: $ws"
    run "$ws" || failed+=("$ws")
done
if [ "${#failed[@]}" -gt 0 ]; then
    printf '::error::%s failed in: %s\n' "$verb" "${failed[*]}"
    exit 1
fi
