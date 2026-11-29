# Android spike: a Rune surface in a Gradle app

Stage F5 asks whether Android screens can be drawn by Rune. This spike answers
the entry question only: can a Rune-drawn surface live in a Gradle Android app
with a working soft keyboard and an accessibility tree TalkBack can read?

**Verdict: PASS**, with two caveats recorded below (the tree is empty until the
first frame that follows input, and the keyboard was proven through the input
method state, not seen in a screenshot).

## What was built

- `extensions/ui/hosts/android`: the crate `systemprompt-ui-android`, a
  cdylib (plus rlib for its tests). `start()` installs the embedded
  systemprompt theme and runs one view through `App::run`;
  `rune::android_main!(start)` is the entry Rune's Kotlin activity calls. The
  view (`spike.rs`) is a themed text field ("Note"), a primary button ("Send")
  and a line that echoes the field and the press count, so a screenshot shows
  that typed text reached the state. A host test drives the same view headless.
- `extensions/ui/spikes/android`: a separate Gradle project (one application
  module). It is not part of `extensions/mobile/android`'s settings and does
  not touch that app. `build.sh` builds the Rust host with the NDK's clang,
  copies each `.so` to `build/jniLibs/<abi>`, then runs the mobile app's
  Gradle wrapper (`--offline`) over this project.
- Rune's Kotlin host (`dev.rune.RuneActivity`, `RuneView`, the
  InputConnection bridge, `RuneClipboardProvider`) is compiled by reference:
  `build.sh` asks `cargo metadata` where the resolved `rune` package lives
  and passes `<checkout>/android/src/main/java` as a Kotlin source directory
  (Gradle property `rune.android.src`). Chosen over a vendored copy so the
  Kotlin side and the Rust side always come from the same pinned rev; a pin
  bump moves both and there is no copy to drift. The manifest names
  `RuneActivity` as the launcher with `dev.rune.lib_name` set to
  `systemprompt_ui_android`.

Pins: compileSdk and targetSdk 36, build tools 36.0.0, NDK 29.0.14206865 (the
mobile app's), Android Gradle plugin 9.5.3, Kotlin Gradle plugin 2.4.21, JDK
17.0.21, minSdk 26, Rust 1.99.1 with `aarch64-linux-android` and
`x86_64-linux-android`.

## Commands

```bash
source /var/www/html/lanes/evidence-h/linux-final/env.sh
export CARGO_BUILD_JOBS=3 ANDROID_HOME=$HOME/Android/Sdk
# both ABIs (default), or one at a time when disk is short:
SPIKE_ABIS=x86_64:x86_64-linux-android bash extensions/ui/spikes/android/build.sh
```

On the emulator (the shared AVD `mobile-phone-pixel7-1080x2400-420`, Android
16, x86_64, swiftshader), every run held `flock /var/www/html/lanes/tools/emu.lock`:

```bash
adb install -r ui-android-spike-debug.apk
adb shell am start -W -n io.systemprompt.ui.spike/dev.rune.RuneActivity
adb exec-out screencap -p > launch.png
adb shell uiautomator dump /sdcard/a.xml && adb pull /sdcard/a.xml
adb shell input tap 540 178            # the field's EditText node centre
adb shell dumpsys input_method | grep mInputShown
adb shell input text 'hello%sspike'
adb shell settings put system accelerometer_rotation 0
adb shell settings put system user_rotation 1   # then restored to 0 and 1
```

## Results on the emulator

| Check | Result |
|-------|--------|
| Install and cold launch | pass: `LaunchState: COLD`, TotalTime 575 to 789 ms (three runs) |
| Surface draws the themed view | pass, release native code (see failure 1 for debug) |
| Tap on the field focuses it | pass: focus ring, caret, selection handle drawn |
| Soft keyboard requested | pass: `mInputShown=true` after the tap |
| Typed text lands in the field and the state | pass: field shows "hello spike", echo line reads "Typed: hello spike" |
| Button press reaches the state | pass: an earlier run's tap on the button counted "Sent 1 times", then 2 |
| Accessibility tree | pass after first input: `EditText` content-desc "Note", text "hello spike", focusable, focused; `Button` "Send", focusable; `TextView` with the echo line; bounds match the drawn widgets |
| Rotation | pass: same process (pid unchanged), activity stays resumed, layout reflows to 2400 x 1080, field text and focus kept, tree bounds follow; back to portrait intact |

Evidence (outside the repository) is in `/var/www/html/lanes/evidence-f/f5-spike/`:
`r4-01-launch.png` to `r4-08-portrait-again.png`, `r4-0*-tree-*.xml`,
`logcat-run4.txt`, the debug-build crash in `logcat-launch.txt`, and the APK.

## What failed, and caveats

1. **Debug native code crashes on the emulator.** With a debug `.so`, the first
   frame dies with SIGSEGV (null at 0x40) inside the emulator's Vulkan driver
   (`vulkan.ranchu.so`), called from
   `ash ... set_debug_utils_object_name` ← `wgpu_hal::vulkan::Device::texture_from_raw`
   ← `rune::render::Renderer::image_texture`. Debug builds turn on wgpu's
   debug labels, and this driver exposes the debug-utils entry without a
   working implementation. `build.sh` now builds release native code. Not a
   blocker for F5 (release is what ships), but a Rune or wgpu change to skip
   object naming when the driver lacks it would let debug builds run on
   emulators; real devices were not tried.
2. **The tree is empty at launch.** The first dump shows one `View` with
   bounds [0,0][0,0]; the Rune nodes appear after the first input-driven frame.
   TalkBack started before any touch may therefore find nothing until the user
   touches the screen. F5 needs this confirmed with TalkBack on, and fixed
   upstream if real (push the first accesskit tree with the first frame).
3. **The keyboard was not seen in a screenshot.** The input method service
   reports the keyboard shown and `adb shell input text` text reaches the
   field, but the screencaps show no keyboard and the layout does not move for
   an inset. The AVD may be running without an on-screen keyboard window being
   captured; `input text` may also arrive as key events rather than through
   `commitText`. F5 should repeat this on a real device with Gboard and check
   `keyboard_inset` moves the content.

Not run: TalkBack itself (only the node tree it would read was dumped), arm64
on device, any physical device.

## Sizes

- Release `libsystemprompt_ui_android.so` (x86_64): 36.6 MB unstripped,
  29.96 MB as packaged (AGP strips it). Debug: 127.8 MB (arm64), 128.5 MB
  (x86_64), 58.4 and 67.9 MB packaged.
- Release x86_64 APK: 32.9 MB of entries (native library 29.96 MB stored,
  dex 2.85 MB). The file on disk read 127 MB because AGP's incremental packager
  reused the earlier debug zip; a clean build gives the entry total.
- Cold start: 575 to 789 ms `TotalTime` on the emulator with swiftshader.

## What F5 needs next

- **min SDK**: the spike runs at minSdk 26 (the mobile app's floor); nothing
  lower was tried.
- **Packaging**: build the host as a Gradle task (or an AAR like the UniFFI
  bindings) per ABI, release profile with symbols split off. Size is the main
  cost: about 30 MB per ABI before any real screen, so an app bundle with
  per-ABI splits is needed.
- **One process with the UniFFI bindings**: two cdylibs in one APK would each
  carry their own Rust std and allocator. The likely shape is one cdylib that
  links both the mobile core and the Rune host, with UniFFI scaffolding and
  `android_main!` exported from the same library, and Rune's activity as one
  activity of the existing app. Not tried here.
- **Theme and fonts**: the embedded systemprompt theme and its fonts render
  correctly on device (screenshots). Dark mode, font scale and density buckets
  other than 420 dpi were not tried.
- The three caveats above (debug-build crash on emulator drivers, tree only
  after first input, keyboard shown and inset on a real device).
