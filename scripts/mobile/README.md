# scripts/mobile

Scripts for the phone app (`extensions/mobile`) and the `mobile` flavour. A
script lives here when a recipe in `mobile.just` and the `Mobile` workflow
both need it, so the two cannot drift; anything one recipe alone needs stays
inline in `mobile.just`.

| Script | Does |
|---|---|
| `toolchain.sh` | prints the pins in `extensions/mobile/shared/toolchain.env` and what this machine has (JDK, Android SDK packages, Rust targets, cargo-ndk, Xcode); fails when the Gradle wrapper, the version catalog, the binding crate's manifest, the Xcode project or the workflow disagree with the pins, or when the binding crate's lockfile does not resolve core at `bridge/CORE_REF` |
| `android-sdk.sh` | installs the pinned Android platform and build tools with `sdkmanager`, and the NDK with `--ndk` |
| `rust-targets.sh` | adds the pinned Rust targets for `android` or `ios` to the toolchain `rust-toolchain.toml` names |
| `android-emulator.sh` | the pinned AVD, headless: `start` (create it when missing, start it, wait for boot), `run` (foreground), `wait`, `status`, `stop`. Runs the emulator directly when this user can open `/dev/kvm`, and in a container otherwise (below); local only, no workflow runs it |
| `android-screenshots.sh` | the device tour: installs the debug APK, serves each part's phone script from the scripted instance over `adb reverse`, drives the app through its accessibility tree and writes one PNG per state, light and dark, with a `manifest.json`; fails on a blank capture or a failed expectation; local only |
| `tour/*.json`, `tour/drive.py` | the tour's parts (`signin`, `shell`, `approvals`, `chat`, `runs`, `schedules`, `inbox`, `documents`, `preferences`) and their driver: each part names a phone script, the states it captures with the steps and the labels expected, and the states it cannot reach with why. Everything is found by the accessible label `extensions/ui/crates/ui-phone` draws, never by a toolkit's id; the driver switches the system animations off and waits 6 seconds after every action, as the software-rendered emulator needs. Starting a run and a new schedule are pages pushed over their lists (`runs.start`, `runs.new_schedule`), not sheets, and Cancel run and Sign out ask once, so the tour presses Sign out twice to sign out and once to capture the question. `drive.py`'s header gives the format |
| `parity.py` | the parity gate against `extensions/mobile/shared/screens.yaml`. Source mode (the default): the phone shell's destination registry (`extensions/ui/crates/ui-phone/src/destinations.tsv`) against the screens, and the states the tour parts capture or declare unreached against the states named. `manifest DIR`: a tour's `manifest.json`. Exemptions, one line with a reason each, are in `parity-exemptions.txt`; a stale one fails. `--self-test` runs it over fixture trees |
| `scripted-instance.sh` | builds core's `systemprompt-scripted-instance` from the core checkout beside this repository (or `MOBILE_CORE_CHECKOUT`) into `target/`, and starts, stops or reports it serving `extensions/mobile/shared/phone-script.json` (or `MOBILE_PHONE_SCRIPT`), named `http://10.0.2.2:8765` for an emulator; local only |
| `bindings-drift.sh` | fails when a native library, a generated source or a signing file is tracked, then rebuilds the one native library, regenerates its Kotlin and compiles `:bindings` and every app source set against them |
| `release-keystore.sh` | writes a throwaway release keystore and `android/keystore.properties` (both ignored by git) for local and dry-run release builds |
| `release-install.sh` | installs the signed release APK on a wiped emulator from the scripted instance's download route over TLS, checks its checksum, size and id, launches it and signs in by pairing code, passing on the device's own tree |
| `ios-tools.sh` | installs the pinned SwiftLint binary, checked against its pinned sha256, into `extensions/mobile/ios/build/tools` (macOS only) |

The build scripts are part of the extension a fork takes with it:
`extensions/mobile/shared/build-android.sh` (`assemble`, `check`,
`connected`, `library`, `release`) and `build-ios.sh`, with the native
step in `env.sh`.

## The emulator in a container

When `/dev/kvm` exists but this user cannot open it (WSL2 without the `kvm`
group, for one) and Docker is usable, `android-emulator.sh` runs the same
emulator binary and AVD in an `ubuntu:22.04` container that is handed
`/dev/kvm`, as this user with the kvm group added, with `$HOME`, the SDK and
`/usr` mounted.

- **adb.** Inside a container the emulator announces itself to an adb server
  on its own loopback, which is not this machine's, and the adb server looks
  for emulators only when it starts. So the script publishes the emulator's
  adb port on `127.0.0.1:5655` (`MOBILE_ANDROID_EMULATOR_ADB_PORT`, outside
  the 5555 to 5585 range adb scans, so no second, offline `emulator-5554`
  appears) and attaches with `adb connect`, again until the device answers:
  Docker accepts the connection before the emulator listens and adb keeps that
  first one offline. The serial is `127.0.0.1:5655`; export
  `ANDROID_SERIAL=127.0.0.1:5655` when another device is attached. `wait`
  and `status` attach too, so after `run` in another terminal, `wait` is
  what connects adb.
- **The instance.** Ports 8760 to 8769 on the container's loopback forward to
  this machine through Docker's host gateway, so `10.0.2.2:8765` inside
  Android reaches a scripted instance listening on `0.0.0.0:8765` here
  (`MOBILE_INSTANCE_BIND=0.0.0.0`). Under Docker Desktop on WSL the WSL
  address itself is not reachable from a container; the gateway is.
- **Stop.** `stop` stops and removes the container. A container removed
  without it leaves the AVD's locks; `start` clears them only when no
  container and no process here runs the AVD, and refuses otherwise.

Proven on WSL2 with Docker Desktop on 2026-11-30: two start, `adb devices`,
`sys.boot_completed`, screencap, stop cycles in a row, about a minute to
boot, and `10.0.2.2:8769` from Android answered by a listener on this machine.

Every script here runs on macOS and Linux with no GNU-only flags, but for
one: container mode in `android-emulator.sh` reads `/dev/kvm`'s group with
GNU `stat -c`, which is fine as that mode exists only on Linux.
`release-install.sh` needs OpenSSL's `x509 -subject_hash_old` (the
Android trust store's file name).

The flavour-wide scripts stay in `scripts/`: `flavour.py` reads
`flavours/mobile/flavour.yaml`, and `flavour-build.sh`, `flavour-smoke.sh`,
`flavour-metrics.sh` and `flavour-setup.sh` exit early for any flavour that
is not an image.
