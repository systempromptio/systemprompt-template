# The iOS app: the Rune phone in a UIKit shell

`extensions/mobile/ios` (`Mobile.xcodeproj`, bundle id `io.systemprompt.mobile`)
is the iOS app, and it is the Rune phone: every screen is drawn by Rune from
`extensions/ui/crates/ui-phone`, mounted on a `CAMetalLayer` by the Rust host
`extensions/ui/hosts/ios` (crate `systemprompt-ui-ios`, a static library).
Swift is only the platform shell (the native-feel spec's N13: one app, nothing
interim). The SwiftUI placeholder it replaced, and the gate spike's separate
Xcode project (`extensions/ui/spikes/ios`, see `docs/ui/ios-spike.md`), are
gone; the spike's view is still in the app behind the `-spike` launch
argument.

## Layout

| Path | What it is |
|------|------------|
| `App/AppDelegate.swift` | UIKit entry: prewarms Rune's GPU pipeline, one scene, one window whose root is `RuneViewController`; the browser sign-in's return URL (`io.systemprompt.mobile:/sign-in`) goes to `sp_ui_phone_open_url` |
| `App/LaunchClock.swift` | logs process start to first presented frame |
| `App/Info.plist` | the URL scheme, a storyboard-free `UILaunchScreen` whose `UIColorName` is `themeBackground`, view-controller status-bar appearance |
| `App/Assets.xcassets` | `AppIcon` (1024 px, from the brand mark) and `AccentColor` |
| `Rune/RuneViewController.swift` | the Metal surface, the display link (paused when Rune is idle, woken by input, Rune's waker or a `wake_after` timer), touches, focus to the text responder, haptics, URLs, status bar style |
| `Rune/RuneSystem.swift` | what the system says between frames: keyboard frame, duration and curve; appearance; reduced motion; text size; background and foreground |
| `Rune/RuneHost.swift`, `Rune/RuneHost.h` | the Swift face of the host's C ABI, and the hand-written header (bridged by `Rune/Mobile-Bridging-Header.h`) |
| `Rune/RuneTextField.swift`, `Rune/RuneAccessibility.swift` | the keyboard's side of a Rune text field (`UITextInput`, marked text) and the VoiceOver elements built from the host's accessibility list |
| `Rune/RuneHaptics.swift` | the host's haptic codes played with `UIFeedbackGenerator`s |
| `Tests/` | hosted unit tests: the generated bindings against core's scripted instance (`BindingSmokeTests`), the launch-screen colours (`ThemeColoursTests`), marked text through the real responder in the spike view (`MarkedTextTests`) |
| `UITests/` | the phone's sign-in heading at launch (`LaunchUITests`); the spike's field and button through accessibility, and the phone against a named instance (`RuneUITests`) |
| `../../ui/generated/ios` | themegen's `Colours.xcassets` and `ThemeDigest.swift`, compiled into the app by reference (the Generated group) |

## Linking: one copy of systemprompt-mobile

The host links core's `systemprompt-mobile` with every feature slice (chat,
runs, approvals, inbox, documents, preferences), so its static library
already holds the whole UniFFI surface. The build generates the Swift bindings
*from that library* with the binding crate's own `uniffi-bindgen`
(`extensions/mobile/core`, built for the Mac) and compiles them into a
Swift-only `SystempromptMobile` module; there is no second Rust archive and no
XCFramework. Per SDK, under `extensions/mobile/ios/build/rust/<sdk>/`:

- `libsystemprompt_ui_ios.a`: the host (a hard link to cargo's output when one
  target is built, else a lipo of them);
- `libSystempromptMobile.a`: the generated Swift, no Rust;
- `include/`: the FFI header, its module map and `SystempromptMobile.swiftmodule`.

The project reads them through `MOBILE_RUST_DIR`
(`$(PROJECT_DIR)/build/rust/$(PLATFORM_NAME)`): the app links
`-lsystemprompt_ui_ios` and force-loads `libSystempromptMobile.a`, so the
bindings are in the app once and the unit tests reach them through the app
(`BUNDLE_LOADER`); `SWIFT_INCLUDE_PATHS` finds the module. The app's own
code calls only the host's C ABI; only the tests import `SystempromptMobile`.

## Commands

```bash
rustup target add x86_64-apple-ios          # from extensions/ui (its 1.99.1 toolchain); aarch64-apple-ios-sim on Apple silicon
just mobile-ios-tools                       # the pinned SwiftLint, once
just mobile-ios                             # library + unsigned simulator build
just mobile-ios-test                        # library + scripted instance + unit and UI tests (result bundle in ios/build/)
just mobile-ios-run                         # install, launch, log + screenshot (ios/build/run.png); `just mobile-ios-run -spike`
just mobile-ios-check                       # SwiftLint --strict, swift-format lint --strict
just mobile-ios-library                     # the Rust step alone
```

Environment: `IOS_SIM_TARGETS` (default `x86_64-apple-ios`; space- or
comma-separated, `aarch64-apple-ios-sim` for Apple silicon), `MOBILE_IOS_DEVICE=1`
(adds `aarch64-apple-ios`), `IOS_SIM_ID` or `MOBILE_IOS_DESTINATION` (default
the iPhone 17 Pro on iOS 26.3), `CONFIG=Release` (Rust release profile),
`MOBILE_INSTANCE_PORT` (the scripted instance's port, default 8765),
`SP_INSTANCE`/`SP_PAIRING` (the phone-against-an-instance UI test),
`CARGO_TARGET_DIR` (default `extensions/ui/target`). Debug Rust builds use
line tables only (`CARGO_PROFILE_DEV_DEBUG`): with full debug info the
simulator library is close to 1 GB. `scripts/ui/ios-spike.sh rust|build|test|run`
is a thin wrapper over `build-ios.sh`.

## Host polish

- **Keyboard motion.** `keyboardWillChangeFrame` and `keyboardWillHide` pass
  `UIKeyboardAnimationDurationUserInfoKey` and `UIKeyboardAnimationCurveUserInfoKey`
  to `sp_ui_set_keyboard_motion(host, duration, curve)` before the inset; the
  inset is set inside `UIView.animate` with that duration and curve
  (`curve << 16` as `AnimationOptions`, the keyboard's private curve 7
  included), and the display link stays awake until the animation's end, so
  Rune draws every frame of it. The host keeps the motion
  (`host::Driver::keyboard_motion`, `keyboard::KeyboardMotion`, with the curve's
  `progress(t)`; `sp_ui_keyboard_motion` reads it back) and hands it to the
  phone state (`PhoneState::set_keyboard_motion`) on its next poll, so docked
  bottoms ride the keyboard on its own duration. Rune itself has no setting for
  it at the pin.
- **Status bar** follows the resolved appearance (`traitCollection`): light
  content in dark, dark content in light, updated on the appearance change.
- **Launch screen**: `UILaunchScreen` with `UIColorName = themeBackground`
  (the generated colour set, light and dark), and the surface's background is
  the same colour until Rune's first frame.
- **App icon**: `storage/files/images/icon.svg` (the brand mark: the chevron
  and slash on the accent tile) drawn full-bleed (iOS masks the corners),
  rasterised at 1024 px with `qlmanage -t -s 1024` and flattened to no alpha
  with `sips` (JPEG round trip); no librsvg here.
- **Haptics**: codes from `hosts/ios/src/haptics.rs`: 1 selection, 10 to 14
  impact light, medium, heavy, soft, rigid, 20 to 22 notification success,
  warning, error, played with `UIFeedbackGenerator(view:)` on iOS 17.5 and
  later. Rune's own haptics and the phone shell's `DevicePlatform::haptic`
  (commit success, deny warning, refused error, the widening confirm step a
  rigid tap) both arrive as these codes; the phone's were dropped before.
