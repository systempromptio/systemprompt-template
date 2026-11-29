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

# Gate G7 for the gallery: every story over each scheme and brand; ARGS --check (tree assertions, no GPU), --update (rewrite expectations), --pixels [ID...] (PNGs, in the pinned image), --sheet; none runs --check then --pixels
ui-tour *ARGS:
    bash scripts/ui/tour.sh {{ARGS}}

# The tour's tree gate inside the pinned headless image, then its advisory PNGs
ui-tour-container:
    bash scripts/ui/snap-container.sh bash scripts/ui/tour.sh

# The contact sheet: the systemprompt light and dark PNG of every story, rendered in the pinned image into extensions/ui/target/tour/sheet/
ui-tour-sheet:
    bash scripts/ui/snap-container.sh bash scripts/ui/tour.sh --sheet

# Open the component gallery's window; ARGS go to it (--brand graphite)
ui-gallery *ARGS:
    bash scripts/ui/cargo.sh gallery {{ARGS}}

# Render one gallery story headless: just ui-snap-story button/busy [light|dark] [systemprompt|graphite]; writes extensions/ui/target/tour/<story>/<brand>-<scheme>.{png,json}
ui-snap-story STORY SCHEME="light" BRAND="systemprompt":
    mkdir -p extensions/ui/target/tour/{{STORY}}
    bash scripts/ui/cargo.sh gallery --scene {{STORY}} --theme {{SCHEME}} --brand {{BRAND}} --size 720x480 --settle --snap target/tour/{{STORY}}/{{BRAND}}-{{SCHEME}}.png --tree target/tour/{{STORY}}/{{BRAND}}-{{SCHEME}}.json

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
