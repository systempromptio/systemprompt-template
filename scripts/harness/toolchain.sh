#!/usr/bin/env bash
# Print the toolchains the harness desktop app builds with: rustc and cargo as
# rustup resolves them from inside extensions/harness (the brand workspace)
# and from inside extensions/ui (the UI workspace, whose desktop host is the
# `harness` binary). Each pins its own channel in its rust-toolchain.toml,
# and rustup picks the toolchain from the working directory, so the two are
# printed from where their builds run. Run by `just harness-toolchain` and by
# the evidence run.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
for dir in extensions/harness extensions/ui; do
    echo "toolchain for $root/$dir"
    (cd "$root/$dir" && rustc -Vv && cargo -V)
done
