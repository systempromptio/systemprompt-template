# Recipes for the harness desktop app. The app is the Rune desktop host
# (crate systemprompt-ui-desktop in extensions/ui, binary `harness`); its
# check, tests, clippy and UI gates run through the ui-* recipes (ui.just).
# These recipes cover what is named harness: the brand workspace
# (extensions/harness, the one crate systemprompt-harness-brand that the host
# depends on by path) and its tests workspace (extensions/harness/tests), each
# with its own lockfile, both on the toolchain
# extensions/harness/rust-toolchain.toml pins; the release build of the app;
# and the evidence run. Imported by the justfile; every recipe is named
# harness-*. The cargo recipes go through scripts/harness/cargo.sh, which runs
# cargo from inside the workspaces so rustup resolves their toolchain; they
# are not under the build coordinator, which covers the root target/ only.

# Print the toolchains the brand workspace and the UI workspace resolve (rustc, cargo)
harness-toolchain:
    bash scripts/harness/toolchain.sh

# Read both brand manifests against their lockfiles (no compile)
harness-resolve:
    bash scripts/harness/cargo.sh resolve

# Type-check the brand crate and its tests
harness-check *ARGS:
    bash scripts/harness/cargo.sh check {{ARGS}}

# Run the brand's tests (extensions/harness/tests, after the brand's own doc tests)
harness-test *ARGS:
    bash scripts/harness/cargo.sh test {{ARGS}}

# Lint both brand workspaces with warnings as errors: brand under the root lint table, its tests under the tests table
harness-clippy *ARGS:
    bash scripts/harness/cargo.sh clippy {{ARGS}}

# Check the formatting of both brand workspaces against the template's rustfmt.toml
harness-fmt-check:
    bash scripts/harness/cargo.sh fmt-check

# Build the release `harness` binary (the Rune desktop host) into extensions/ui/target/release
harness-build-release *ARGS:
    bash scripts/harness/cargo.sh build-release {{ARGS}}

# Supply chain over both brand workspaces (cargo-deny, the template's deny.toml)
harness-deny:
    bash scripts/harness/cargo.sh deny

# The headless harness against a real agents-flavour server with a scripted model upstream (no inference): scripts/harness/e2e/README.md
harness-e2e *ARGS:
    bash scripts/harness/e2e/run.sh {{ARGS}}

# Hold the live window (home, mid-reply, model picker, approval, sign-in) to the native bar over a data root `harness login --stdin --data-root` signed in; no window, exits 1 on a violation
harness-tour-live DATA_ROOT *ARGS:
    bash scripts/ui/cargo.sh hello --tour live --data-root {{DATA_ROOT}} {{ARGS}}

# Run the suites, the package and the desktop state tour on this machine into an untracked evidence/<host>-<timestamp>/ folder; uploads nothing
harness-evidence *ARGS:
    bash scripts/harness/evidence/run {{ARGS}}

# The evidence command's dry run against its fixture: installs, builds and launches nothing
harness-evidence-dry FIXTURE="scripts/harness/evidence/fixture/pass":
    bash scripts/harness/evidence/run --dry-run --fixture {{FIXTURE}} --out-root target/evidence-dry-run
