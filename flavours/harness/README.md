# harness

The desktop app: a native window on Windows, macOS and Linux. It is the one
flavour that is not a server image, which `artefact: desktop` in
`flavour.yaml` says; every other flavour is `artefact: image`, the default.

It is the `harness` binary of the Rune desktop host
(`extensions/ui/hosts/desktop`, crate `systemprompt-ui-desktop`), built from
`extensions/ui`, a cargo workspace separate from the root one with its own
`Cargo.lock`, so the server images never compile the Rune toolkit and the
desktop build never compiles the server closure. It
names no root cargo feature, ships no `services/` subtree and has no profile
overlay: `flavour.yaml` holds `name`, `description`, `artefact` and
`workspace`, and `scripts/flavour.py check` refuses the image keys here.

## What works today

The UI workspace holds the theme, components, views and the desktop host;
`extensions/ui/Cargo.toml` lists its members. The product identity per
brand and channel is the one crate in `extensions/harness`
(`systemprompt-harness-brand`, which the host depends on by path), with its
tests in a second workspace under `extensions/harness/tests`.

```bash
just flavours                 # lists harness beside the image flavours
just harness-check            # type-check the brand's two workspaces
just harness-test             # the brand's tests
just harness-clippy           # warnings as errors
just harness-build-release    # extensions/ui/target/release/harness
just harness-e2e              # the headless harness against a real agents-flavour server
just harness-evidence         # suites and the state tour into an untracked evidence folder
```

Packaging exists for two systems: `packaging/harness/windows/package.ps1`
builds an NSIS installer, and `packaging/harness/macos/bundle.sh` builds the
`.app` bundle. There is no Linux package; on Linux the release binary is run
directly.

The `Harness` workflow (`.github/workflows/harness.yml`) runs on every push.
Windows: check, tests, release build, installer, silent install and
uninstall. macOS: check, tests, release build. Linux: formatting, the source
gates, the core pin and supply chain in one job; check and tests in another.

The image recipes accept the name and say so rather than failing:
`just docker-build harness`, `just smoke harness`, `just metrics harness`
and `just setup harness` each print that the flavour is not an image and exit
0. `just metrics all` and the `Flavours` workflow measure the image flavours
only.

## What is not there yet

`scripts/flavour-build.sh` and `scripts/flavour-smoke.sh` branch on
`artefact` but the desktop branch only prints a message: building the
installers and launching the packaged app to the sign-in gate are not wired
into the flavour recipes. Nothing is signed, and no release has been made.
