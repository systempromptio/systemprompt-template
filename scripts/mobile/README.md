# scripts/mobile

Scripts for the phone apps (`extensions/mobile`) and the `mobile` flavour. A
script lives here when a recipe in `mobile.just` and the `Mobile` workflow
both need it, so the two cannot drift; anything one recipe alone needs stays
inline in `mobile.just`.

| Script | Does |
|---|---|
| `toolchain.sh` | prints the pins in `extensions/mobile/shared/toolchain.env` and what this machine has (JDK, Android SDK packages, Rust targets, cargo-ndk, Xcode); fails when the Gradle wrapper, the version catalog, the binding crate's manifest, the Xcode project or the workflow disagree with the pins, or when the binding crate's lockfile does not resolve core at `bridge/CORE_REF` |
| `android-sdk.sh` | installs the pinned Android platform and build tools with `sdkmanager`, and the NDK with `--ndk` |
| `rust-targets.sh` | adds the pinned Rust targets for `android` or `ios` to the toolchain `rust-toolchain.toml` names |
| `android-emulator.sh` | creates the AVD from the pinned system image when it is missing and starts it headless (`start`, `run`, `wait`, `stop`); local only, no workflow runs it |
| `android-screenshots.sh` | the screenshot tour: installs the debug APK (`MOBILE_APP_ID_SUFFIX` for a suffixed id) on the connected device or emulator, serves each part's phone script from the scripted instance over `adb reverse`, drives the app by its test tags and writes one PNG per state, light and dark, into a directory with a `manifest.json` (captures, unreached states with why, notes); fails on a capture that is one flat colour; local only |
| `tour/<part>.sh` | the tour's parts, sourced by `android-screenshots.sh`: `shell` (sign-in and home), `approvals`, `chat`, `runs` and `inbox`. Each defines `tour_<part>` (called once per theme) and may define `manifest_<part>`, which writes its unreached states and notes to `manifest.d/<part>.json`. `MOBILE_TOURS` names the parts to run, in order (default `shell approvals chat runs inbox`). The approvals, chat and inbox parts pull their instrumented gallery tests' captures (they need the test APK); the runs part pulls RunsFlowTest's paused captures when it is sourced |
| `parity.py` | the parity gate against `extensions/mobile/shared/screens.yaml`. Source mode (the default; `just mobile-android-check` and the `Mobile` workflow's Android job): every screen has a route in the navigation table (`feature/api/.../Screens.kt`) and every route a screen, every route of `Routes.kt` is in the table and registered, and the states the tour draws or declares unreached (`tour/*.sh` and the instrumented tests' captures) are exactly the states `screens.yaml` names. `manifest DIR [--only FEATURE,...]`: a tour's `manifest.json` has every state in light and dark and none extra. Every finding is listed. Exemptions, one line with a reason each, are in `parity-exemptions.txt`; a stale one fails, so the list only shrinks. `--self-test` runs it over fixture trees (`just preflight-static`) |
| `scripted-instance.sh` | builds core's `systemprompt-scripted-instance` from the core checkout beside this repository (or `MOBILE_CORE_CHECKOUT`) into `target/`, and starts, stops or reports it serving `extensions/mobile/shared/phone-script.json` on the loopback, named `http://10.0.2.2:8765` for an emulator; local only |
| `bindings-drift.sh` | fails when a generated binding source or native library is tracked, then regenerates the library and its Kotlin from the pinned core and compiles the `:bindings` AAR and every app source set against them; the `bindings-drift` job of the `Mobile` workflow |
| `ios-tools.sh` | installs the pinned SwiftLint binary, checked against its pinned sha256, into `extensions/mobile/ios/build/tools` (macOS only) |

The build scripts themselves are part of the extension a fork takes with it:
`extensions/mobile/shared/build-android.sh` and `build-ios.sh`, with the
Rust library step in `env.sh` and the phone script the instrumented tests
read (`phone-script.json`).

Every script here runs on macOS and Linux: no GNU-only flags.

The flavour-wide scripts stay in `scripts/`: `flavour.py` reads
`flavours/mobile/flavour.yaml`, and `flavour-build.sh`, `flavour-smoke.sh`,
`flavour-metrics.sh` and `flavour-setup.sh` exit early for any flavour that
is not an image.
