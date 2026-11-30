# extensions/mobile

The phone apps: an iOS app in SwiftUI and an Android app in Jetpack Compose,
written twice and kept alike. This is the `mobile` flavour
(`flavours/mobile/`). The apps are clients of an instance: they run nothing
locally, and everything that is behaviour (sign-in, sync, typed calls, event
streams, a state machine per feature) will come from one shared Rust library
that both apps call through generated bindings.

Xcode builds `ios/` and Gradle builds `android/`. `core/` is the Rust
binding library both apps load: a cargo workspace of its own, excluded from
the root workspace, so the server build never compiles a phone target and the
phone build never compiles the server. The server image sees none of this
(`.dockerignore`).

## State

As of 2026-11-30. The Android app has real sign-in, a home screen,
approvals, runs, chat, inbox, documents and preferences, drawn from the
shared Rust library through generated Kotlin.

**The Compose app is the working baseline, not the final front end.** Under
front-end stage F5 the phone is redrawn in Rune feature by feature, approvals
first. Until a feature's Rune screens land, its Compose module is what the
gates, the instrumented tests and the screenshot tour prove the shared library
against. A Compose module is deleted only after its Rune replacement passes
the same gates: the parity gate against `shared/screens.yaml`, the flow and
gallery tests, and the tour. The Compose app gets no further design polish.

- **Built and tested:** one Gradle module per screen group
  (`android/feature/README.md` is the contract); navigation built from the
  features the build includes and the instance admits; the whole of sign-in
  (instance address, browser sign-in, pairing by camera scan or typed code,
  the key-trust prompt and a changed key, first sync, a managed device, every
  refusal the library reports); home; the screen a disabled feature draws.
- **Built and tested, per feature** (core e6f8b2f83b, emulator, scripted
  instance): approvals (the queue and a request with its decision);
  runs (the list with compact filters, a run's events and outputs, starting
  and cancelling, schedules); chat (agents, a conversation with stop and
  retry and held calls linked to their approvals, the composer with uploads
  and dictation, and the history); inbox (the notification feed, the
  permission to post notifications, this device's push token, and a
  notification opened by its id and handed on to the screen it leads to);
  documents (the listing searched by name and read page by page, and a
  document's facts with its comment thread, people shown by the names the
  instance gives them); preferences (account and instance, appearance,
  notifications, the admitted features, diagnostics, sign-out).
- **Test counts:** 114 JVM tests pass. On the emulator the default run passes
  49 instrumented tests (43 more skip there: the flow suites that need their
  own phone script, and the gallery tests, which draw only when the tour asks);
  ApprovalsFlowTest passes 12, RunsFlowTest 5, ChatFlowTest 11,
  InboxFlowTest 10, DocumentsFlowTest 6 and PreferencesFlowTest 4 against
  their scripts, and the five gallery suites pass 13. The tour captures 335
  screenshots, 169 in light and 166 in dark.
- **Absent:** passkey sign-in (the instance has no ceremony for it); a second
  brand; a signed release build, the update prompt and the managed
  configuration schema.
- **The parity gate:** `scripts/mobile/parity.py` checks the navigation table
  and the states the tour draws against `shared/screens.yaml` on every
  `just mobile-android-check` and in the `Mobile` workflow, and a tour's
  manifest with `parity.py manifest OUT`. `screens.yaml` names every state
  the app draws, so iOS (and Rune) are held to all of them. The exemptions
  left (`scripts/mobile/parity-exemptions.txt`) are two states the tour
  cannot reach: a second brand, and the restore at launch, which finishes before the window can be read.
- **Never run:** the app on a real phone; push delivery.

The iOS app is still the blank, themed screen showing the app name. It does
not link the library: its Rust library step builds nothing and says so.

The Android app builds and passes its checks on Linux. **The iOS project was
written by hand on a machine with no Xcode: it has never been opened or
built.** Its first build is the `Mobile` workflow's macOS job.

### Running the emulator, the tests and the tour

`just mobile-android-emulator` starts the pinned 1080 by 2400, 420 dpi AVD
headless. It needs to open `/dev/kvm`. On a machine whose user cannot (WSL2
without the `kvm` group, for one), run the same AVD in a container that is
handed the device, publish its adb port on the loopback and run the tests with
`MOBILE_INSTANCE_ORIGIN=http://127.0.0.1:8765` so the device reaches the
scripted instance over `adb reverse`; boot takes about 30 seconds.

```bash
just mobile-android-check                # lint, ktlint, detekt, JVM tests; rustfmt and clippy over core/
just mobile-android-test                 # instrumented tests against the scripted instance
just mobile-android-screenshots OUT      # the tour: one PNG per state, light and dark, with a manifest
```

The tour fails on a capture that is one flat colour. A person still has to
look at the captures: the tour proves a state was reached, not that it is
drawn well.

## Layout

```
extensions/mobile/
  ios/                         an Xcode project (Mobile.xcodeproj, scheme Mobile)
    App/                       entry point, the root screen, strings (Localizable.xcstrings), assets
    Design/                    the theme and palette; components over generated brand assets
    Features/                  one directory per screen group (none yet)
    Tests/  UITests/           unit tests; launch and UI tests
  android/                     a Gradle project (Kotlin DSL, wrapper committed)
    app/                       entry point, the application class that starts the library and holds its App; src/test, src/androidTest
    bindings/                  the shared library and its generated Kotlin as one Android library module (and AAR); all build output
    design/                    the theme and palette; components over generated brand resources
    feature/                   one module per screen group: api, sign-in, home, and the six opt-in features (README.md is the contract)
    gradle/libs.versions.toml  the version catalog, which is the dependency allowlist
  core/                        the binding library: a cargo workspace of one crate, with its own Cargo.lock
    src/lib.rs                 core's surface re-exported, this crate's own namespace, and the JNI entry (core's android_initialiser!)
    src/bin/uniffi-bindgen.rs  the generator, from the same UniFFI release the library links
  shared/
    toolchain.env              every pinned version
    env.sh                     sourced by the scripts: the pins, ANDROID_HOME, the Rust library step
    build-android.sh           the Rust library step, then gradlew assembleDebug, check, the AAR or the instrumented tests
    build-ios.sh               the Rust library step (a stub), then xcodebuild for the simulator, or the linters
    phone-script.json          what core's scripted instance serves the tests: one run, two pairing codes, the Android client
    scripts/                   further phone scripts, one per situation a test or the tour needs (empty home, delayed sync, a refused credential, a required feature)
    screens.yaml               the screens and states both apps draw
```

## The binding library

The apps do not import Rust source. `core/` links core's `systemprompt-mobile`
crate, which annotates the shared surface (`App`, `SignIn`, `Session`, `Home`,
`FeatureAdmission`, the six feature surfaces, `Instances`, `diagnostics()` and
the one error type; its README lists them), adds this crate's own annotated
items (`library_version()` today) and builds one library. Each of core's
feature slices is a Cargo feature of `core/` of the same name (`chat`, `runs`,
`approvals`, `inbox`, `documents`, `preferences`; all on by default), and
`MOBILE_FEATURES` picks the set a build links (`all`, `runs,approvals`,
`chat`, ...). The generator reads
that library and writes one Kotlin package for each annotated crate:
`uniffi.systemprompt_mobile` and `uniffi.systemprompt_mobile_app`. A fork
exports its own Rust to the apps by annotating it in `core/`, without
changing core.

`build-android.sh` runs the step before Gradle:

1. `cargo ndk` builds `libsystemprompt_mobile_app.so` for arm64-v8a,
   armeabi-v7a and x86_64 into `android/bindings/build/rust/jniLibs/`.
2. The crate's `uniffi-bindgen` binary (feature `cli`, built for the host)
   generates Kotlin from one of those libraries into
   `android/bindings/build/generated/uniffi/kotlin/`.

The `:bindings` Gradle module compiles that Kotlin and packages the
libraries; `:app` depends on it, and `build-android.sh aar` builds it as
`bindings-release.aar` for an app built elsewhere. Both are build output and
neither is tracked; `scripts/mobile/bindings-drift.sh` fails when either is,
or when the app no longer compiles against bindings regenerated from the
pinned core. The Kotlin calls the library
through JNA, and its `suspend` functions use kotlinx-coroutines.

The library's HTTP client verifies certificates with the system's verifier,
which on Android is reached through the JVM. `MobileApplication` therefore
loads the library and calls `NativeLibrary.initialisePlatform` with the
application context once, before anything else; the Kotlin half of that
verifier is the `org.rustls:rustls-platform-verifier` artefact, whose version
`:bindings` reads from `core/Cargo.lock` so the two halves cannot differ. The
JNI symbol is defined in `core/src/lib.rs` with core's `android_initialiser!`
under the name of this app's `NativeLibrary` class; a fork that moves the
class renames the symbol there.

The core the crate links is a git dependency on the rev in `bridge/CORE_REF`.
`scripts/core-pin.sh` moves it with the root's and `tests/`' entries and
re-resolves `core/Cargo.lock`; `scripts/core-patch.sh on <checkout>` switches
all three to a local core checkout. The lint table in `core/Cargo.toml` is the
root's, copied; keep them identical.

The two apps mirror each other's structure and names, so a change is made in
the same place twice: `Design/AppTheme.swift` and
`design/.../AppTheme.kt` (both over themegen's colours in
`extensions/ui/generated/`), the string `app_name` in both catalogues, the
test id `root.title` in both launch tests. Until the iOS app links the
library, its root screen is still `App/RootScreen.swift`, and the Android
screen under `feature/sign-in` has no iOS counterpart.

The Xcode project uses file-system-synchronised groups: a source file added to
`App/`, `Design/`, `Features/`, `Tests/` or `UITests/` is part of its
target with no edit to `project.pbxproj`. On Android, `design/` and
`feature/sign-in/` are compiled by `:app` as further source directories until
each becomes a module of its own.

## Building

```bash
just mobile-toolchain          # the pins, what this machine has, and whether the pins agree
just mobile-android-sdk --ndk  # install the pinned platform, build tools and NDK with sdkmanager
just mobile-rust-targets       # add the pinned Android Rust targets to the pinned toolchain
just mobile-android-library    # the shared library for every Android ABI, and its Kotlin (FEATURES: all, runs,approvals, chat, ...)
just mobile-android-aar        # the same as one AAR
just mobile-bindings-drift     # nothing generated is tracked; the app compiles against regenerated bindings
just mobile-android-check      # the parity gate; rustfmt and clippy over core/; Android lint, ktlint, detekt, the JVM unit tests
just mobile-android            # the debug APK
just mobile-android-install    # install it on the connected device or emulator and launch it
just mobile-android-emulator   # create and start a headless emulator (stop: just mobile-android-emulator stop)
just mobile-android-test       # the instrumented tests on it, against core's scripted instance
just mobile-android-screenshots OUT   # one PNG per state of the first screen, into the directory OUT
just mobile-scripted-instance  # core's scripted instance alone (start, stop, status), for trying the app by hand
just mobile-ios-check          # SwiftLint and swift-format (macOS only)
just mobile-ios                # the simulator build, unsigned (macOS only)
```

Android needs JDK 17 and an Android SDK with the pinned NDK: `ANDROID_HOME`,
or the SDK in its default place (`~/Android/Sdk` on Linux,
`~/Library/Android/sdk` on macOS). The library step needs the Rust toolchain
in `rust-toolchain.toml` with the three Android targets, and cargo-ndk at
the pinned version (`cargo install cargo-ndk --version 4.1.2 --locked`).
`MOBILE_RUST_PROFILE=release` builds the library with the release profile.
iOS needs macOS with Xcode 16 or later; on any other system `just mobile-ios`
refuses and says so. `shared/toolchain.env` holds every version;
`scripts/mobile/toolchain.sh` fails when the Gradle wrapper, the version
catalog, the binding crate's manifest, the Xcode project or the workflow
disagree with it, or when `core/Cargo.lock` does not resolve core at
`bridge/CORE_REF`.

## Tests

The JVM unit tests (`just mobile-android-check`) cover the view model: it is
written against a small interface, `InstanceDirectory`, so a test stands in
for the shared library, which only loads on a device.

The instrumented tests (`just mobile-android-test`) need a running emulator
or device, and run each test in a process of its own (the AndroidX test
orchestrator, keeping the app's data between tests). They read core's
scripted instance (`scripts/mobile/scripted-instance.sh`, built from the core
checkout beside this repository or `MOBILE_CORE_CHECKOUT`), which serves
`shared/phone-script.json` on this machine's loopback, port 8765
(`MOBILE_INSTANCE_PORT`), and names itself `http://10.0.2.2:8765`, which is how
an emulator reaches it; the recipe restarts it so its one-use pairing codes
are fresh. The tests:

- `LaunchTest`, `InstanceDiscoveryTest`: the first screen shows the app name
  and the core version, and finds the scripted instance by its address.
- `ScriptedInstanceProofTest`: through the generated Kotlin alone, discovery,
  sign-in by pairing code, the key accepted and the first sync, the feature
  admission, home, and one run's stream followed to its end.
- `KeystoreSealerTest`: the credential is sealed under the app's Keystore key,
  signs in again in a new process, and fails closed once the key is deleted.
- `TlsPolicyTest`: the system verifier accepts a publicly trusted host (when
  the emulator has a network), rejects a self-signed one (an `openssl
  s_server` the recipe starts on port 8766), and plain HTTP to a public host
  is refused while the development instance at 10.0.2.2 is admitted.

Plain HTTP is decided by the library alone (Android's network security
configuration does not reach its sockets): the app passes a `CleartextPolicy`
in `AppFacts`, listing `10.0.2.2`, `127.0.0.1` and `localhost` in the debug
build and nothing in the release build (`BuildConfig.CLEARTEXT_HOSTS`), and
every other `http://` address is refused with `CleartextRefused`. An emulator
that cannot reach this machine at 10.0.2.2 (one in a container, a device on a
cable) runs the tests with `MOBILE_INSTANCE_ORIGIN=http://127.0.0.1:8765`,
which reads both servers over adb reverse; `MOBILE_INSTANCE_BIND` sets the
address they listen on.

The iOS tests (`xcodebuild test`) need a simulator; no recipe starts one yet.

The `Mobile` workflow (`.github/workflows/mobile.yml`) builds the shared
library, runs the Android checks and builds the debug APK on Linux, and runs
the iOS checks and simulator build on macOS. Both builds are unsigned and
store nothing. No job starts an emulator.

## Standards

| Concern | iOS | Android |
|---|---|---|
| Formatting | swift-format (`ios/.swift-format`), `lint --strict` | ktlint (`android/.editorconfig`) |
| Linting | SwiftLint (`ios/.swiftlint.yml`), `--strict` | detekt (`android/config/detekt/detekt.yml`) and Android lint |
| Warnings | errors, in the compiler and the linters | errors, in the compiler and the linters |
| No behaviour in the app | a SwiftLint rule refuses direct networking | a detekt rule refuses networking imports |
| Strings | the String Catalog, never a literal | string resources, never a literal |
| Dependencies | none; a package is a reviewed change | the version catalog; an entry is a reviewed change |
| Rust (`core/`) | rustfmt, clippy with the root's lint table, warnings are errors | the same crate |

No credential, key, keystore or provisioning profile is tracked. Signing
templates are in `packaging/mobile/`.

## What a fork owns

A fork takes this directory with its other extensions and ships its own
branded apps.

| A fork changes freely | A fork cannot change |
|---|---|
| Brand, icons, product name, default instance, identifiers | How credentials are sealed; that the native side holds no secret |
| Themes | Manifest trust and the key-trust prompt's existence |
| Any screen, navigation and layout | The approval rule: only the owner decides, a timeout denies |
| Which optional features are shown | Features the instance disables or requires |
| Its own Rust members for logic | The push payload carrying no content |

The reference app's identifier is `io.systemprompt.mobile` (the Android
`applicationId` and `namespace`, the iOS bundle identifier) and its display
name is the string `app_name`. A fork changes the identifier in
`shared/toolchain.env`, `android/app/build.gradle.kts` and the Xcode
project's build settings, and the name in both string catalogues and the
project's `INFOPLIST_KEY_CFBundleDisplayName`. A later build step generates
all of these, and the palettes and icons, from one brand declaration.

## Licence

MIT, like the rest of the template. The apps link core's crates through the
binding library, as the web and desktop extensions link them.
