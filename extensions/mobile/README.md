# extensions/mobile

The phone app: one Android app (`io.systemprompt.mobile`) whose screens are
drawn by Rune from the shared phone shell, and an iOS project that has never
been built. This is the `mobile` flavour (`flavours/mobile/`). The app is a client
of an instance: it runs nothing locally, and all behaviour (sign-in, sync,
typed calls, event streams, a state machine per feature) is core's
`systemprompt-mobile` crate.

## The Android app

`android/app` is the Rune host's Kotlin side: `MainActivity` extends Rune's
activity, `MobileApplication` loads the native library once, and the
activity hands the platform services (Keystore, camera scan, dictation, push,
pickers) to Rust. The Rust side is `extensions/ui/hosts/android`
(`systemprompt-ui-android`): the phone shell behind Rune's Android entry,
with `core/` (the binding crate, `systemprompt-mobile-app`) linked in. Its
README is the host's contract.

There is one phone shell, `extensions/ui/crates/ui-phone`, drawn by both the
Android host and the iOS host (`extensions/ui/hosts/ios`). The Android host
is moving onto it from the older shell in `extensions/ui/crates/ui-views/src/phone`
in the current series of changes; until that move is built and run on a
device, the Android app on `ui-phone` is the target, not a validated state.

The APK carries **one native library**, `libsystemprompt_ui_android.so`. It
holds the shell, the views and the whole UniFFI surface, with every feature
slice linked; there is no per-build feature selection. The Kotlin the activity
calls is generated from that library by `core/`'s own `uniffi-bindgen`.
`android/bindings` packages the library per ABI, the generated Kotlin and
Rune's Kotlin activity from the UI workspace's pin, all under its `build/`
and never tracked (`scripts/mobile/bindings-drift.sh` holds that).

There is no Compose in the app: the Compose screens, `android/design` and
the `android/feature` modules are deleted. The Gradle build is `:app` and
`:bindings` only. The native step builds `arm64-v8a` and `x86_64`;
`armeabi-v7a` is dropped because Rune at its pin does not build it.

## Building

`shared/build-android.sh [assemble|check|connected|library|release]` runs
the native step first (`cargo ndk` for each ABI in `shared/toolchain.env`,
then the Kotlin generation), then Gradle: the debug APK; rustfmt, clippy,
Android lint, ktlint, detekt and the JVM tests; the instrumented tests; the
native step alone; or the release APK signed from the signing input
(`scripts/mobile/release-keystore.sh` writes a throwaway one), verified with
apksigner.

```bash
just mobile-toolchain          # the pins, what this machine has, and whether the pins agree
just mobile-android-sdk --ndk  # the pinned platform, build tools and NDK
just mobile-rust-targets       # the pinned Android Rust targets
just mobile-android            # the debug APK
just mobile-android-check      # the parity gate, then build-android.sh check
just mobile-android-install    # install the debug APK on the connected device or emulator and launch it
just mobile-android-emulator   # the pinned AVD, headless (start, run, wait, status, stop)
just mobile-android-test       # the instrumented tests, against core's scripted instance
just mobile-android-screenshots OUT   # the device tour into OUT
just mobile-bindings-drift     # nothing generated is tracked; the app compiles against regenerated bindings
just mobile-scripted-instance  # core's scripted instance alone (start, stop, status)
```

The release build and its install proof are `build-android.sh release` and
`scripts/mobile/release-install.sh`, which installs the signed APK on a wiped
emulator from the instance's download route and signs in.

Android needs JDK 17, an Android SDK with the pinned NDK (`ANDROID_HOME`, or
the SDK in its default place), the pinned Rust targets and cargo-ndk at the
pinned version. `shared/toolchain.env` holds every version.

## The emulator

`just mobile-android-emulator` starts the pinned 1080 by 2400, 420 dpi AVD
headless. When this user can open `/dev/kvm` it runs directly. When
`/dev/kvm` is there but closed to this user (WSL2 without the `kvm` group)
and Docker is usable, it runs the same AVD in a container handed `/dev/kvm`,
attaches adb at `127.0.0.1:5655` (export `ANDROID_SERIAL=127.0.0.1:5655`
when another device is attached) and forwards ports 8760 to 8769, so
`10.0.2.2:8765` reaches a scripted instance started with
`MOBILE_INSTANCE_BIND=0.0.0.0`. `scripts/mobile/README.md` explains why.

## Proof

- **Behaviour**: the scenarios are data in core,
  `crates/tests/mobile-feature-tests/scenarios`, run through
  `systemprompt-mobile` against the scripted instance; `shared/scenarios/README.md`
  indexes them.
- **The device**: the capture tour, `scripts/mobile/tour` (`*.json` per
  area, driven by `drive.py`), reaches each state of `shared/screens.yaml` and finds
  everything by accessible label, in light and dark.
- **The navigation table**: `scripts/mobile/parity.py` holds the shell's
  destination registry and the tour's states to `shared/screens.yaml`.
- **Platform proofs** Kotlin owns run as instrumented tests: the Keystore
  sealer, the TLS policy, and a paired phone following a run.

Never run: the app on a real phone; push delivery. Absent: passkey sign-in (the
instance has no ceremony for it) and a second brand.

## Layout

```
extensions/mobile/
  android/          the Gradle project: app (the Rune host's Kotlin), bindings (build output)
  core/             the binding crate: its own cargo workspace and Cargo.lock, linked by the Rune host
  ios/              an Xcode project written without Xcode; never opened or built
  shared/
    toolchain.env   every pinned version
    env.sh          sourced by the scripts: the pins, ANDROID_HOME, the native step
    build-android.sh, build-ios.sh
    phone-script.json, scripts/   what core's scripted instance serves the tests and the tour
    scenarios/      the scenario index
    screens.yaml    the screens and states the app draws
```

The core `core/` links is a git dependency on the rev in `bridge/CORE_REF`;
`scripts/core-pin.sh` moves it with the root's and `tests/`' entries.

## What a fork owns

| A fork changes freely | A fork cannot change |
|---|---|
| Brand, icons, product name, default instance, identifiers | How credentials are sealed; that the native side holds no secret |
| Themes | Manifest trust and the key-trust prompt's existence |
| Which optional features are shown | Features the instance disables or requires |
| Its own Rust members for logic | The approval rule: only the owner decides, a timeout denies |
| | The push payload carrying no content |

The identifier is `MOBILE_APP_ID` in `shared/toolchain.env` and
`android/app/build.gradle.kts`.

## Licence

MIT, like the rest of the template.
