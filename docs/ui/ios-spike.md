# iOS spike: a Rune surface in a UIKit app

> The spike's shell is the iOS app now (`extensions/mobile/ios`, see
> `docs/ui/ios-app.md`): the files named below under `extensions/ui/spikes/ios`
> moved there (`RuneSpike/*.swift` to `App/` and `Rune/`, the header to
> `Rune/RuneHost.h`, the tests to `Tests/MarkedTextTests.swift` and
> `UITests/RuneUITests.swift`), the spike's view is behind the app's `-spike`
> launch argument, and `scripts/ui/ios-spike.sh` wraps
> `extensions/mobile/shared/build-ios.sh`. The record below is as of the gate.

Stage F7 is gated on whether iPhone screens can be drawn by Rune with a
working keyboard (including input-method composition) and a tree VoiceOver can
read. Rune at our pin (`7b4354bb`) has `embed::LayerHost` on a
`CAMetalLayer` and builds for iOS, but no iOS keyboard bridge and no iOS
accessibility adapter (AccessKit has none). This spike builds both in our
host, on Rune's public API, without forking Rune, and checks them on the iOS
26.3 simulator.

**Verdict: PASS on the simulator**, for the checks below. Not covered: a real
iPhone, and VoiceOver itself (the simulator has no VoiceOver; the elements are
checked through XCUITest, which reads the same `UIAccessibility` elements, and
by host tests). The F7 exit still needs the signed device check.

## What was built

- `extensions/ui/hosts/ios` (crate `systemprompt-ui-ios`, staticlib + rlib).
  `host::mount` puts any Rune app state and view on a layer through
  `LayerHost::from_core_animation_layer`; `host::Driver` is the one
  object-safe face the C ABI drives, so the phone shell (`ui-phone`) mounts
  the same way from its own create entry over `abi::create`. The C ABI
  (`abi.rs`, `abi_text.rs`, `abi_out.rs`; header
  `spikes/ios/RuneSpike/RuneHost.h`) covers: create on a layer (points,
  scale, appearance, a waker callable from any thread), frame (reporting
  `drew`, `animating`, `wake_after` and focus), resize, touch (id, phase,
  point, `UITouch.timestamp`), text (insert, delete backward, set and unmark
  marked text, paste), focus queries (key, editable, secure, multi-line,
  search; the focused field's text and selection in UTF-16; field and caret
  rectangles), settings in (dark, reduced motion, safe area, keyboard
  inset), haptics and URL requests out, and the accessibility list and its
  actions. `sp_ui_spike_create` mounts the spike view (`spike.rs`): a
  heading, a `ui-components` text field ("Note"), a primary button ("Send")
  and a line echoing the field and the press count, at the bottom of the
  screen with bottom padding `max(safe area, keyboard inset)`, as the Android
  spike's.
- `extensions/ui/spikes/ios`: a hand-written Xcode project (`RuneSpike`),
  UIKit only (no SwiftUI). One view controller whose view's layer is a
  `CAMetalLayer`; a `CADisplayLink` that pauses when a frame reports neither
  `animating` nor pending input and is woken by input, by Rune's waker, or by
  a timer for `wake_after`; touch forwarding; keyboard frame notifications to
  the keyboard inset; the safe area; `registerForTraitChanges` for dark;
  the reduce-motion notification; haptic codes played with
  `UIFeedbackGenerator(view:)`; URL requests opened with `UIApplication`.
- `scripts/ui/ios-spike.sh rust|build|test|run`: builds the Rust library for
  the simulator slice(s) (`x86_64-apple-ios` on this Intel Mac; set
  `IOS_SIM_TARGETS` to add `aarch64-apple-ios-sim`, which is lipo'd in),
  then `xcodebuild`; `test` exports the XCUITest screenshots from the result
  bundle; `run` installs, launches, prints the app's log and takes a
  screenshot.

### Keyboard and marked text

A Rune text field's keyboard side is `RuneTextField`, a transparent
`UITextInput` view laid over the field Rune draws (it takes no touches; the
surface gets them). When a frame reports that focus moved to an editable
element, the view keyed like that element becomes first responder, so UIKit
raises the keyboard; when focus leaves, it resigns. Typed text goes in as
`Ime::Commit` (as Rune's Android host does for `commitText`), into a secure
field as `Key::Text`; delete backward is `Key::Backspace`; marked text is
`Ime::Preedit` with its selection converted from UTF-16 units to bytes;
`unmarkText` is `finish_composition`; a commit while composing replaces the
composition. The view keeps a mirror of the field's text and selection for
UIKit's questions and resyncs it from Rune after each frame that applied
input. The caret rectangle UIKit asks for (candidate bar placement) is
Rune's caret.

### VoiceOver: built in Swift from a list made in Rust

`a11y.rs` flattens `Runtime::accessibility_json` (Rune's public rendering of
its AccessKit tree, names resolved as AccessKit resolves them, bounds in
window points) into a reading-order list: kind (button, link, header, text,
image, text field, search field, secure field, toggle, adjustable), label,
value, hint (placeholder or description), frame, focused, selected,
disabled, checked, and supported actions. Leaf controls are one item each;
containers contribute their children. Swift builds the elements from that
list: `UIAccessibilityElement` subclasses with traits from the kind and
states and frames in the surface's space (`accessibilityFrameInContainerSpace`),
and for text fields the `RuneTextField` view itself, so the element VoiceOver
and XCUITest reach is the one holding keyboard focus. Activate, increment and
decrement go back through `Runtime::accessibility_action` by the item's key
(an item without a key is activated by a tap at its centre). Elements are
reused by key across rebuilds; a rebuild posts
`UIAccessibility.layoutChanged`, and the first one, made right after the
first frame inside `viewDidLayoutSubviews`, posts `screenChanged`, so the
tree is there at launch, before any input.

Swift rather than Rust with objc2: the elements need subclassing (activate,
increment, decrement) and one of them must be a real `UITextInput` view in
the hierarchy, which is plain UIKit in Swift and a lot of `define_class!`
unsafe code in Rust. The tree logic (what an item is, its kind, states and
actions) stays in Rust, where it is unit-tested on every target.

## Commands

```bash
rustup target add x86_64-apple-ios aarch64-apple-ios-sim aarch64-apple-ios   # for the 1.99.1 toolchain, from extensions/ui
defaults write com.apple.iphonesimulator ConnectHardwareKeyboard -bool false  # show the software keyboard
scripts/ui/ios-spike.sh test             # library, app, XCTest + XCUITest on the iPhone 17 Pro (iOS 26.3)
scripts/ui/ios-spike.sh run              # install, launch, log + screenshot
CONFIG=Release scripts/ui/ios-spike.sh build
# Rust checks for the crate (from extensions/ui)
cargo test --locked -p systemprompt-ui-ios
cargo clippy --locked -p systemprompt-ui-ios --all-targets -- -D warnings
cargo clippy --locked -p systemprompt-ui-ios --target x86_64-apple-ios -- -D warnings
```

## Results (Xcode 26.3, iOS 26.3 simulator, iPhone 17 Pro, Intel Mac, 2026-11-30)

| Check | Result |
|-------|--------|
| (a) Accessibility tree at launch | pass: before any input, XCUITest finds the "Note" field, the "Send" button, the echo text ("Typed:  \| Sent 0 times") and the "Enterprise Demo" heading, with frames matching the drawn widgets; host test `the_tree_is_there_at_launch_before_any_input` |
| (b) Tap shows the keyboard, field not covered | pass: the tap focuses the field (focus ring, caret), the software keyboard comes up, and the field, the button and the echo line move above it; the test waits for `field.maxY <= keyboard.minY` and `button.maxY <= keyboard.minY`; screenshot `xcuitest-2-keyboard.png`; host test for the inset |
| (c) Debug build runs | pass: every run above is the Debug build (Rust `dev` profile, line tables) |
| (d) Typed and marked text reach the state | pass: XCUITest types "hello" and the echo reads "Typed: hello \| Sent 1 times"; the hosted XCTest drives the real first responder with `insertText`, `setMarkedText("にほ")` (echo unchanged while composing), `unmarkText` (echo "aにほ"), `setMarkedText("か")` + `insertText("課")` (commit replaces the composition: "aにほ課"), `deleteBackward` ("aにほ", selection 3 in UTF-16); host test `marked_text_composes_then_commits` |
| (e) XCUITest through the accessibility elements | pass: `testFieldAndButtonThroughAccessibility` finds the field and button by label, taps, types, taps Send and asserts the echo element's label and the field's value |
| Cold launch to first frame | Debug: 674, 676, 788 ms (process start to the first presented frame, shader cache warm); the first launch after install took 17.5 s. Release: 949 to 1078 ms (three runs), the first launch after a reinstall 7.5 s. The first-launch cost is Metal shader compilation, which the simulator does on the CPU; these are simulator numbers on an Intel Mac, not device numbers |

Evidence (outside the repository): `/Users/edward/harness-programme/ios/evidence/ios-spike/`
(screenshots `xcuitest-1-launch.png`, `xcuitest-2-keyboard.png`,
`xcuitest-3-typed-and-sent.png`, `debug-launch.png`, `release-launch.png`;
the result bundle; the xcodebuild, cargo test and clippy logs).

## Findings and caveats

1. **`ui-components` did not build for iOS at the core pin**: it linked core's
   harness with `client-screens` for two size-class constants, and that
   feature pulls `systemprompt-engine`, whose platform modules name Linux,
   macOS and Windows only. Lane IOS-C's working-tree change (the constants
   inlined, the harness dependency dropped) fixes it; this crate depends on
   `ui-components` and needs that change to build for iOS. `ui-views` still
   links the engine.
2. **Rune's native Metal backend refuses in the simulator**: its OS gate reads
   `kern.osproductversion`, which in the simulator is the host's macOS (15),
   and compares it with the iOS floor (16), so it logs "Rune's Metal backend
   needs macOS 13 or iOS 16; drawing with wgpu" and draws with wgpu's Metal
   backend. The host asks for the native backend (`prewarm_gpu_on(Metal)`); a
   device reporting iOS 26 would get it. Launch argument `-RuneGpuBackend wgpu`
   forces wgpu. An upstream fix is to read the simulator's iOS version.
3. **Key-addressed actions are ambiguous with several fields**: rune-kit keys
   the editable node inside every `TextInput` `input`, and Rune's public
   `accessibility_action` and the tree's `author_id` use the bare key, not
   the path. With one field it is exact; a screen with two fields needs unique
   inner keys from rune-kit or a public node-id action in Rune.
4. **No keyboard-type hint on iOS**: Rune's soft-keyboard query
   (`focused_editable_input`, with `InputMode`) is Android-only at the pin; the
   host reads the focused role from the tree, so only a search field gets its
   keyboard (`.webSearch`) and secure fields get secure entry.
5. **Rune takes no selection from the host**: caret moves UIKit makes (space-bar
   trackpad) are not passed on, and a replacement UIKit asks for
   (`replace(_:withText:)`, an autocorrection) is applied at Rune's caret by
   deleting backwards, which is right only when the range ends at the caret.
6. XCUITest types the field as a TextView, not a TextField: the element is a
   `UITextInput` view carrying `UITextField`'s traits, not a `UITextField`.
   The test accepts either; VoiceOver speaks the text-entry trait.
7. Pressing Send moves Rune's focus to the button, so the keyboard drops after
   the press (`xcuitest-3-typed-and-sent.png`). That is the view's focus
   behaviour, not the host's; a composer would keep focus on the field.
8. Dynamic Type: `LayerHost::frame` reads the iOS text size itself every
   frame on iOS, so the shell only wakes a frame on
   `UIContentSizeCategory.didChangeNotification`. `LayerHost` has no
   surface reattach on iOS, so going to the background pauses the display
   link and keeps the surface.
9. Disk: with full debug info the simulator target directory is about 7 GB
   and the debug static library close to 1 GB; the script defaults
   `CARGO_PROFILE_DEV_DEBUG=line-tables-only` (about 2.5 GB). Objects built
   by `cc` (blake3's assembly) target the SDK's iOS and the linker warns
   against the app's 17.5 deployment target; harmless.
