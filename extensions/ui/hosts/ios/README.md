# iOS host

The Rust side of the iOS app: a `staticlib` (plus `rlib` for its tests)
that the iOS app (`extensions/mobile/ios`, `Mobile.xcodeproj`) links. It
mounts any Rune app state and view on a `CAMetalLayer` through Rune's
`embed::LayerHost` (`host::mount`) and answers the Swift shell through a C
ABI (`abi`, `abi_text`, `abi_out`, `phone`; header
`extensions/mobile/ios/Rune/RuneHost.h`): frames, touch, keyboard text and
marked text, focus and the focused field, the accessibility list and its
actions, system settings in (appearance, reduced motion, safe area, the
keyboard's inset and the duration and curve of its animation), haptics and URL
requests out. `sp_ui_phone_create` mounts the phone shell
(`systemprompt-ui-phone`) over core's `systemprompt-mobile`, which this crate
links with every feature slice, so the library carries the whole UniFFI
surface and the app's generated Swift bindings call into it; `sp_ui_spike_create`
mounts the gate spike's view (`spike.rs`), behind the app's `-spike` launch
argument.

The text, focus, accessibility, keyboard-motion and haptic-code logic works
without a layer and is tested headless on every target (`src/tests.rs`,
`src/keyboard_tests.rs`). The app is built by
`extensions/mobile/shared/build-ios.sh` (`just mobile-ios`,
`just mobile-ios-test`); see `docs/ui/ios-app.md`. The gate spike's result is
in `docs/ui/ios-spike.md`.
