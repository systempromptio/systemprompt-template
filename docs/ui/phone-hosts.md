# Rune phone hosts at the pin

Rune checkout at the pin: `~/.cargo/git/checkouts/rune-c9b805e9ed8a3730/7b4354b/` (rev `7b4354bbbab514357c23e9eee29f9aa67cadac09`). Paths below are relative to it.

Feeds the entry decisions of F5 (Android) and F7 (iOS).

## Android: yes, a host exists

- Rust side: `crates/rune/src/platform/android/`: `host.rs` (JNI bridge, `RegisterNatives` in `JNI_OnLoad`), `machine.rs` (surface, pause/resume, rotation, insets, Back), `surface.rs`, `touch.rs`, `input.rs`, `editor.rs`, `ime_window.rs`, `selection*.rs`, `picker.rs`, `haptics.rs`, `a11y.rs`, `logcat.rs`. Entry macro `rune::android_main!`; the crate is a `cdylib` (`examples/android-hello/Cargo.toml`).
- Kotlin side: `crates/rune/android/src/main/java/dev/rune/`: `RuneActivity.kt`, `RuneView.kt` (a `SurfaceView` driven by `Choreographer`), `RuneInputConnection.kt`, `RuneSelectionOverlay.kt`, `RuneClipboard.kt`, `RuneClipboardProvider.kt`.
- Activity type: a plain `Activity` (`dev.rune.RuneActivity`), not `NativeActivity`; winit's event loop is not used at run time (`ANDROID.md`, first paragraph), though winit is compiled with `android-native-activity` (`crates/rune/Cargo.toml:242-243`). Manifest: `meta-data dev.rune.lib_name`, `windowSoftInputMode="adjustNothing"`, a NoActionBar theme (`ANDROID.md`, "Writing an Android Rune app"). An embedding app can host `RuneView` in its own activity.
- Surface: `ANativeWindow` into `rune::embed::LayerHost` (`crates/rune/src/platform/embed.rs`), Vulkan or GLES through wgpu (`Cargo.toml:234-243`, `gles` feature), surviving surface destroy and recreate.
- Keyboard and input method: `RuneInputConnection` with composing regions, `setSelection`, `deleteSurroundingText`, UTF-16 offset mapping and `restartInput` (`platform/android/ime_window.rs:1-30`); `setImeState` called from `host.rs:286`; soft keyboard inset as `Cx::keyboard_inset()`.
- TalkBack: `accesskit_android` 0.9 (`Cargo.toml:236`) behind an `AccessibilityNodeProvider` and touch-exploration hover, with JNI methods `nativeA11yCreateNodeInfo`, `nativeA11yFindFocus`, `nativeA11yPerformAction`, `nativeA11yHover` (`platform/android/a11y.rs:1-40`).
- Build tooling: `scripts/android-run.sh` builds a signed debug APK without Gradle (aapt2, d8, zipalign, apksigner, kotlinc, keytool). Needs `rustup target add aarch64-linux-android x86_64-linux-android`, `ANDROID_HOME` with a platform and build-tools, an NDK (`ANDROID_NDK_LATEST_HOME` or `$ANDROID_HOME/ndk/*`), and a JDK. Gradle integration, minimum SDK, Keystore, push and camera are ours (F5-A2). Examples: `examples/android-hello`, `examples/android-gallery`.
- Not checked here: no SDK, NDK or emulator on this machine; nothing was built for Android. F5-A1 must build `android-hello` and our view inside our Gradle app and have a person check the keyboard and TalkBack on a phone.

## iOS: no host

- There is no `crates/rune/src/platform/ios` and no Swift host in the checkout (the only `.swift` files are macOS scripts and research). Rune's `PLAN.md` lists iOS as milestone M6 ("iOS shell, `UITextInput`, `RuneView` for embedding in SwiftUI", around line 601), not done.
- What exists: `rune::embed::LayerHost` can draw into a caller-supplied `CAMetalLayer` (`crates/rune/src/platform/embed.rs:1-3`; `ARCHITECTURE.md:117` "used for iOS and embedded Apple views"), wgpu or Rune's Metal backend on iOS (`Cargo.toml:109-113`), and iOS `cfg` exclusions across `window.rs` and `platform.rs`. The vendored winit keeps its iOS backend (`vendor/winit/src/platform_impl/ios/`), unused by Rune.
- Missing: text input (no `UITextInput`/`UIKeyInput` anywhere in `crates/rune/src`), a VoiceOver bridge (the `accessibility` feature wires Windows, macOS, Linux and Android only, `a11y/mod.rs:6` and `:42-47`; no `accesskit_ios` dependency), touch and lifecycle glue, and build tooling.
- A host would need: an Xcode project with a `UIView` backed by `CAMetalLayer` and `CADisplayLink` driving `LayerHost`; a `UITextInput` implementation mapped to `rune::Ime`; a `UIAccessibility` bridge from the AccessKit tree; a static library for `aarch64-apple-ios` and the simulator targets; a Mac to build and sign.

## Answer for the entry decisions

- F5: the spike can open. Rune has an Android host with keyboard, input method and TalkBack paths at the pin; it is unproven on a device here.
- F7: the gate is not met. Rune at the pin has no iOS host, no iOS text input and no VoiceOver bridge. F7 stays closed until upstream ships them (or the owner decides to build them, which is not in this plan).
