# Recipes for the phone apps (extensions/mobile): a Gradle project for Android
# and an Xcode project for iOS, over one Rust binding library
# (extensions/mobile/core, its own cargo workspace). Imported by
# the justfile; every recipe is named mobile-*. The pins are in
# extensions/mobile/shared/toolchain.env. The Android recipes need JDK 17 and
# an Android SDK with the NDK (ANDROID_HOME, or the SDK in its default place),
# the Android Rust targets and cargo-ndk; the iOS recipes need macOS with
# Xcode.

MOBILE_SHARED := "extensions/mobile/shared"
MOBILE_APK := "extensions/mobile/android/app/build/outputs/apk/debug/app-debug.apk"

# Print the mobile toolchain pins and what this machine has; fail on pin drift
mobile-toolchain:
    bash scripts/mobile/toolchain.sh

# Install the pinned Android platform and build tools with sdkmanager (--ndk adds the NDK)
mobile-android-sdk *FLAGS:
    bash scripts/mobile/android-sdk.sh {{FLAGS}}

# Add the pinned Rust targets for PLATFORM (android or ios) to the pinned toolchain
mobile-rust-targets PLATFORM="android":
    bash scripts/mobile/rust-targets.sh {{PLATFORM}}

# Build the one native library (the Rune host linking the binding crate) for every Android ABI, generate its Kotlin and copy Rune's Kotlin into the :bindings module
mobile-android-library:
    bash {{MOBILE_SHARED}}/build-android.sh library

# Build the signed release APK of the Rune host app
mobile-android-release:
    bash {{MOBILE_SHARED}}/build-android.sh release

# Create or check the release keystore the release build signs with
mobile-android-release-keystore *FLAGS:
    bash scripts/mobile/release-keystore.sh {{FLAGS}}

# Install a release APK on the connected device (default: the one mobile-android-release built)
mobile-android-release-install APK="":
    bash scripts/mobile/release-install.sh {{APK}}

# Regenerate the bindings from the pinned core; fail if generated sources are tracked or the app no longer compiles against them
mobile-bindings-drift:
    bash scripts/mobile/bindings-drift.sh

# Build the Android debug APK (the Rust library first)
mobile-android:
    bash {{MOBILE_SHARED}}/build-android.sh assemble

# The parity gate (screens and states against shared/screens.yaml); rustfmt and clippy over the binding crate; Android lint, ktlint, detekt and the JVM unit tests (warnings are errors)
mobile-android-check:
    python3 scripts/mobile/parity.py
    bash {{MOBILE_SHARED}}/build-android.sh check

# Install the debug APK on the connected device or emulator and launch it
mobile-android-install: mobile-android
    #!/usr/bin/env bash
    set -euo pipefail
    source "{{MOBILE_SHARED}}/env.sh"
    adb="${ANDROID_HOME:+$ANDROID_HOME/platform-tools/adb}"
    [ -n "$adb" ] && [ -x "$adb" ] || adb="$(command -v adb || true)"
    [ -n "$adb" ] || { echo "mobile: adb not found (platform-tools under ANDROID_HOME, or on PATH)" >&2; exit 1; }
    [ "$("$adb" get-state 2> /dev/null || true)" = device ] || { echo "mobile: no device or emulator is connected, or more than one is (set ANDROID_SERIAL): \`$adb devices\` lists them" >&2; exit 1; }
    "$adb" install -r "{{MOBILE_APK}}"
    "$adb" shell am start -n "$MOBILE_APP_ID/.MainActivity"

# A headless emulator for the Rune app, the tour and the release install: start (the default), run, wait or stop
mobile-android-emulator ACTION="start":
    bash scripts/mobile/android-emulator.sh {{ACTION}}

# The instrumented tests on the connected device or emulator, against core's scripted instance and a self-signed HTTPS origin
mobile-android-test:
    bash {{MOBILE_SHARED}}/build-android.sh connected

# Every sign_in.* and shell.* state of shared/screens.yaml, light and dark, into OUT with a manifest.json, from the connected device or emulator
mobile-android-screenshots OUT *FLAGS:
    bash scripts/mobile/android-screenshots.sh {{OUT}} {{FLAGS}}

# Core's scripted instance with shared/phone-script.json: start (the default), stop or status (an emulator reaches it at http://10.0.2.2:8765)
mobile-scripted-instance ACTION="start":
    bash scripts/mobile/scripted-instance.sh {{ACTION}}

# Build the iOS app (the Rune phone in a UIKit shell) for the simulator, unsigned, with the Rune host library linked in (macOS only)
mobile-ios:
    bash {{MOBILE_SHARED}}/build-ios.sh build

# The Rune iOS host (extensions/ui/hosts/ios) as a static library for IOS_SIM_TARGETS, and the Swift generated from it compiled as the SystempromptMobile module (ios/build/rust)
mobile-ios-library:
    bash {{MOBILE_SHARED}}/build-ios.sh library

# The iOS unit and UI tests on the simulator (IOS_SIM_ID or MOBILE_IOS_DESTINATION), against core's scripted instance on the loopback (macOS only)
mobile-ios-test:
    bash {{MOBILE_SHARED}}/build-ios.sh test

# Build, install and launch the iOS app on the simulator, print its log and save a screenshot (ARGS: launch arguments, -spike for the spike view)
mobile-ios-run *ARGS:
    bash {{MOBILE_SHARED}}/build-ios.sh run {{ARGS}}

# Install the pinned SwiftLint into extensions/mobile/ios/build/tools (macOS only)
mobile-ios-tools:
    bash scripts/mobile/ios-tools.sh

# SwiftLint and swift-format over the iOS sources (macOS only; warnings are errors)
mobile-ios-check:
    bash {{MOBILE_SHARED}}/build-ios.sh check

# Core's phone scenario runner over every scenario file, from MOBILE_CORE_CHECKOUT (default ../systemprompt-core); a scenario that cannot run names what it lacks
mobile-scenarios:
    cd "${MOBILE_CORE_CHECKOUT:-{{justfile_directory()}}/../systemprompt-core}/crates/tests" && cargo test --locked -p systemprompt-mobile-feature-tests every_scenario_passes_or_names_what_it_lacks -- --nocapture
