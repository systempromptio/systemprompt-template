# Recipes for the native UI (extensions/ui): a cargo workspace separate from
# the root one, with its own lockfile, on the toolchain
# extensions/ui/rust-toolchain.toml pins, depending on Rune at the one rev in
# extensions/ui/rune.lock-rev. Imported by the justfile; every recipe is named
# ui-*. Each cargo recipe goes through scripts/ui/cargo.sh, which runs cargo
# from inside extensions/ui and builds into extensions/ui/target; these
# recipes are not under the build coordinator, which covers the root target/
# only. Headless rendering (ui-snap, ui-tour) is the main way to look at the UI.

# Type-check every UI crate (the first run builds Rune)
ui-check *ARGS:
    bash scripts/ui/cargo.sh check {{ARGS}}

# Run the UI workspace's tests, the headless element-tree tests among them
ui-test *ARGS:
    bash scripts/ui/cargo.sh test {{ARGS}}

# Lint the UI workspace with warnings as errors
ui-clippy *ARGS:
    bash scripts/ui/cargo.sh clippy {{ARGS}}

# Check the UI workspace's formatting against the template's rustfmt.toml
ui-fmt-check:
    bash scripts/ui/cargo.sh fmt-check

# Open the desktop host's hello window
ui-hello *ARGS:
    bash scripts/ui/cargo.sh hello {{ARGS}}

# Render the desktop host headless; ARGS are Rune's flags (--snap PNG --tree JSON --settle --size WxH --theme dark|light --scene NAME); none writes extensions/ui/target/snap/hello.{png,json}
ui-snap *ARGS:
    bash scripts/ui/cargo.sh snap {{ARGS}}

# Build the pinned headless image (extensions/ui/tools/headless) and run ARGS in it; none runs the 20-run variance report
ui-snap-container *ARGS:
    bash scripts/ui/snap-container.sh {{ARGS}}

# Render every state in extensions/ui/tour.states over each scheme and size into extensions/ui/target/tour/
ui-tour *ARGS:
    bash scripts/ui/tour.sh {{ARGS}}

# Generate every theme artefact (web tokens, Android colours, iOS catalogue, theme.schema.json); --check compares instead (G2), --version prints each theme's digest
ui-themegen *ARGS:
    bash scripts/ui/cargo.sh themegen {{ARGS}}

# Gate G10: one Rune rev everywhere, no Rune outside extensions/ui, the upstream patch set, no expired temporary patch
ui-pin-check:
    bash scripts/check-rune-pin.sh
    bash scripts/check-rune-pin.sh --self-test

# Move extensions/ui to another Rune commit: just ui-rune-bump <rev> [--rune-dir DIR]
ui-rune-bump REV *ARGS:
    bash scripts/rune-bump.sh {{REV}} {{ARGS}}
