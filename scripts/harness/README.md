# scripts/harness

Scripts for the harness desktop app: the Rune desktop host (crate
`systemprompt-ui-desktop` in `extensions/ui`, binary `harness`) and the
brand workspace it depends on (`extensions/harness`). A script lives here
when a recipe in `harness.just` and another caller (the pre-commit hook, the
evidence run) both need it, so the two cannot drift; anything one recipe alone
needs stays inline in `harness.just`.

| Script | Does |
|---|---|
| `toolchain.sh` | prints `rustc -Vv` and `cargo -V` as resolved from inside `extensions/harness` and from inside `extensions/ui`, the two directories whose `rust-toolchain.toml` the app's builds use |
| `cargo.sh` | runs `resolve`, `check`, `test`, `clippy`, `fmt-check` or `deny` from inside `extensions/harness` and then `extensions/harness/tests`, so rustup resolves the workspace's own toolchain (`fmt-check` uses the template's, for its `rustfmt.toml`); both build into `extensions/harness/target` unless `CARGO_TARGET_DIR` is set. `build-release` builds the `harness` binary from inside `extensions/ui` into `extensions/ui/target/release` |
| `walk/walk.sh` | the scripted walk of the real Windows window, run from WSL with no person in it: bundles HEAD to the Windows checkout and builds it there, signs a copy of the app in on its own data root (`harness --data-root`, a token minted on the local instance), runs each `walk/steps/*.json` against the window through `walk/walk.ps1` (pointer presses posted to that one window, typed keys and part positions through `harness --drive`), and writes the frames and `sheet.png` (`walk/sheet.py`) under `captures/<commit>/` on the Windows side. A segment named `*.fresh` starts signed out. The installed app is never touched |
| `evidence/run`, `evidence/run.ps1` | the evidence run on macOS and Windows: the steps in `evidence/steps.txt` into an untracked `evidence/<host>-<timestamp>/` folder, `evidence/index.sh` writes its page |

The check, tests, clippy and UI gates of the app itself run through the
`ui-*` recipes (`ui.just`, `scripts/ui/cargo.sh`).

Every script here runs on macOS and Linux, and under Git Bash on a Windows
runner: no GNU-only flags.

The flavour-wide scripts stay in `scripts/`: `flavour.py` reads
`flavours/harness/flavour.yaml`, `flavour-build.sh`, `flavour-smoke.sh`,
`flavour-metrics.sh` and `flavour-setup.sh` branch on its `artefact`.
