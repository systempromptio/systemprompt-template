# extensions/harness

The brand of the harness desktop app: `brand/`, the crate
`systemprompt-harness-brand`, which holds the compile-time product identity
per brand and channel (names, app id, URL scheme, default instance, data
roots). The app itself is the Rune desktop host, crate
`systemprompt-ui-desktop` in `extensions/ui/hosts/desktop`, binary
`harness`; it depends on this crate by path. It is the `harness` flavour
(`flavours/harness/`).

This directory is a cargo workspace of its own. The root `Cargo.toml` lists it
under `exclude`, and it has its own `Cargo.lock`, so brand and its tests are
checked without building the UI workspace or the server closure. `tests/` is
a second workspace, excluded from this one the way the root excludes its own
`tests/`, with its own `Cargo.lock` and the template's tests lint table.

## Members

| Member | Package | Holds |
|---|---|---|
| `brand/` | `systemprompt-harness-brand` | the brand and channel identity: names, app id, URL scheme, default instance (a Dev build opens on the local server, a release build names none and the sign-in gate asks), data roots |

`tests/` holds `sp-brand-tests`, which tests brand through its public API:
the identity table, that no two builds share an app id, scheme, data root or
display name, and the default instance per channel. `tests/tour/states.txt`
is the old desktop tour's state list, kept only as the rows
`extensions/ui/hosts/desktop-tour/tour/PORTED.tsv` accounts for
(`scripts/check-tour-ledger.sh`).

## Configuration

| Concern | Where it lives |
|---|---|
| Toolchain | `rust-toolchain.toml` here. rustup resolves it from the working directory, so cargo runs from inside this directory (`scripts/harness/cargo.sh`) |
| Formatting | the template's `rustfmt.toml`, found by rustfmt walking up from here; it needs the template's nightly, which `just harness-fmt-check` selects |
| Clippy thresholds | the template's `clippy.toml`, found by walking up from here |
| Lint levels | `[workspace.lints]` in this `Cargo.toml`: the root table, copied unchanged (cargo reads it per workspace). `tests/Cargo.toml` carries the template's tests table |
| Supply chain | the template's `deny.toml`, found by walking up. Both workspaces are in the justfile's `workspaces` (`just deny`, `just machete`, `just audit`) |
| Lockfile | `Cargo.lock` here, and `tests/Cargo.lock` |
| Build output | `target/` here for both workspaces (`scripts/harness/cargo.sh` sets it) |

No core crate is named here, so `scripts/core-pin.sh` and
`scripts/core-patch.sh` do not touch these manifests; the desktop app's core
pin is the UI workspace's (`core-pin.sh --ui`).

## Recipes

```bash
just harness-toolchain      # rustc and cargo as this workspace and extensions/ui resolve them
just harness-resolve        # cargo metadata --locked
just harness-check          # cargo check --workspace --all-targets --locked
just harness-test           # cargo test --workspace --locked
just harness-clippy         # cargo clippy --workspace --all-targets --locked -- -D warnings
just harness-fmt-check      # rustfmt --check under the template's toolchain
just harness-build-release  # the release `harness` binary, extensions/ui/target/release
just harness-deny           # cargo deny check
just harness-evidence       # suites, package and desktop state tour into an untracked evidence folder
```

Every recipe but `harness-build-release` covers this workspace and then
`tests/`. `harness.just` at the repository root holds them. The app's own
check, tests, clippy and UI gates are the `ui-*` recipes (`ui.just`).

## Licence

MIT, like the rest of the template.
