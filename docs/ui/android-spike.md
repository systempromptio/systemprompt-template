# Android spike: a Rune surface in a Gradle app

> **Superseded.** The spike's view and its activity are gone. The Android
> host is now the real app: the Rust side is `extensions/ui/hosts/android`
> behind Rune's Android entry, and the Kotlin side is the `:app` module of
> `extensions/mobile/android` (`io.systemprompt.mobile.MainActivity` over
> `dev.rune.RuneActivity`). See `extensions/ui/hosts/android/README.md`.
> The host draws the one phone shell, `extensions/ui/crates/ui-phone`, which
> the iOS host draws too; its move off the older shell in
> `extensions/ui/crates/ui-views/src/phone` is in progress and not yet run
> on a device. Compose is gone from the app (the `design` and `feature`
> modules are deleted), the APK carries `arm64-v8a` and `x86_64` only
> (`armeabi-v7a` is dropped), and device captures come from the tour in
> `scripts/mobile/tour`. What follows is the spike's record as it was run;
> paths and scripts it names may no longer exist.

Stage F5 asks whether Android screens can be drawn by Rune. This spike answers
the entry question only: can a Rune-drawn surface live in a Gradle Android app
with a working soft keyboard and an accessibility tree TalkBack can read?

**Verdict: PASS**, with the caveats the owner set as the condition for porting
screens worked through in lane F5-A0 (section "F5-A0: the owner's condition"
below): (a) the accessibility tree at launch is closed, (b) the keyboard
inset is closed except that no capture on this headless emulator shows the
keyboard's pixels, (c) the debug build on the emulator is closed (by the
cause, not by GLES, which cannot make a device there at the pin).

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
adb shell am start -W -n io.systemprompt.ui.spike/.SpikeActivity   # dev.rune.RuneActivity before F5-A0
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

## F5-A0: the owner's condition

Lane F5-A0 changed the spike so the condition could be tested, then ran it on
the same AVD (`mobile-phone-pixel7-1080x2400-420`, Android 16, API 36,
x86_64, `-gpu swiftshader_indirect`, three-button navigation, LatinIME).
Evidence is in `/var/www/html/lanes/evidence-m/f5-a0/` (`index.md` names each
file). Rune file references are to the pinned checkout,
`~/.cargo/git/checkouts/rune-c9b805e9ed8a3730/7b4354b/`.

What changed in the spike:

- The host crate depends on `systemprompt-ui-components` instead of
  `systemprompt-ui-views`: ui-views now links core's screen models
  (`systemprompt-engine`), which do not compile for `target_os = "android"`,
  so the Android build was broken on `future` before this lane.
- The view puts the field, the button and the echo line at the bottom, as a
  composer, under a list row; the row opens a detail page (`src/detail.rs`).
- `SpikeActivity` (`spikes/android/src/main/kotlin/...`) extends Rune's
  activity: it primes the accessibility tree, reports reduce motion, logs
  predictive back and excludes a band of the left edge from system gestures.
- `build.sh` takes `SPIKE_PROFILE=debug`; the host reads
  `debug.systemprompt.ui.gpu` to pin an adapter and logs Rune's pick.

Commands (each device session under `flock -o /var/www/html/lanes/tools/emu.lock`;
`-o` matters: an adb server started inside the lock otherwise inherits it and
holds it after the script ends):

```bash
SPIKE_ABIS=x86_64:x86_64-linux-android bash extensions/ui/spikes/android/build.sh
SPIKE_PROFILE=debug SPIKE_ABIS=x86_64:x86_64-linux-android bash extensions/ui/spikes/android/build.sh
bash /var/www/html/lanes/evidence-m/f5-a0/s1-release.sh   # first pass
bash /var/www/html/lanes/evidence-m/f5-a0/s3-final.sh     # final builds
```

### (a) Accessibility tree at launch: CLOSED

Three cold launches, no input after the last one, then `uiautomator dump`:
`s3-a-tree-release.xml` (release) and `s3-c-tree-debug.xml` (debug) both
hold the row (`View`, "Quarterly review"), the field (`EditText`,
content-desc "Note", bounds [84,2019][996,2065]), the button (`Button`,
"Send") and the echo line (`TextView`), with bounds that match
`s3-a-release.png`. Logcat (`s3-logcat-release.txt`): "accessibility tree has
5 root children after 5 surface frames, 0 nudges".

Cause: Rune builds the tree only once a client asks for it.
`crates/rune/src/a11y/mod.rs:118-123`, `Activation::request_initial_tree`,
returns `None`; accesskit_android answers that first request with an empty
placeholder (`View` [0,0][0,0], as in `s0-tree-1s.xml` from the old APK), and
Rune builds the real tree on a later frame. The old APK did fill in by the
second dump (`s0-tree-6s.xml`); the first client still saw nothing.

Host workaround: `SpikeActivity` asks for the root node itself once the
surface is up, so the tree is built and live before any client looks, and
pauses and resumes the view (one more Rune frame) while the root still has no
children. Smallest upstream change: build the tree eagerly on Android and have
`request_initial_tree` return the last built `TreeUpdate` (or the host call
`AccessibilityLink::activate` when the first page is made), so the first
frame carries it. Not literal first frame: on this software-rendered emulator
the tree is live within the first five surface frames (about 4 to 6 s after
`onCreate` just after a cold boot). TalkBack itself was not run.

### (b) Keyboard shown, field and button above it: CLOSED for the layout, NOT CLOSED for the screenshot

`show_ime_with_hard_keyboard` was already 1 on this AVD. After a tap on the
field (`s3-b-input-method.txt`): `mInputShown=true`, the `InputMethod` window
`isVisible=true` with `mGivenContentInsets=[0,1625][0,0]`, so the keyboard
covers y 1625 to 2400. The view pads its bottom by
`max(safe_area bottom, keyboard_inset)`, and the tree with the keyboard up
(`s3-b-tree-keyboard.xml`) has the field at [84,1244][996,1290], the button at
[63,1361][1017,1466] and the echo line ending at 1562, all above 1625; at rest
they sit at 2019 to 2337 (`s3-a-tree-release.xml`). Text typed with
`input text` lands (`s1-b-typed.png`, `s1-b-tree-typed.xml`). Host test
`the_keyboard_pushes_the_field_and_the_button_above_it` checks the same
headless.

Not closed: neither `screencap` (`s3-b-keyboard-screencap.png`) nor the
emulator console's `screenrecord screenshot` (`s3-b-keyboard-console.png`)
shows the keyboard's pixels, although LatinIME is the active input method and
its window is visible; the lifted layout is in both. A screenshot with the
keyboard drawn needs a windowed emulator or a phone; that is the one part of
the condition this machine cannot show.

### (c) Debug build on the emulator: CLOSED

Cause: with debug assertions, `wgpu_types::InstanceFlags::default()` is
`from_build_config()` = `debugging()` (wgpu-types 30.0.2
`src/instance.rs:244-273`). Rune makes its instance from
`InstanceDescriptor::new_without_display_handle()` without `with_env()`
(`crates/rune/src/render/device.rs:518-522`), so `WGPU_DEBUG=0` cannot clear
it; wgpu-hal then enables `VK_EXT_debug_utils` (`vendor/wgpu-hal/src/vulkan/instance.rs:282`)
and names objects (`vendor/wgpu-hal/src/vulkan/device.rs:68`), and the
emulator's driver dies in it: `vulkan.ranchu.so
(vk_common_SetDebugUtilsObjectNameEXT+283)`, SIGSEGV at 0x40
(`s2-c-logcat-vulkan.txt`, reproduced on the new debug build).

The GLES route does not work here at the pin. With the adapter pinned to
"Android Emulator OpenGL ES Translator (Google SwiftShader)" (`Gl`), Rune
logs "android surface attach failed: no GPU device: Limit
'max_compute_workgroups_per_dimension' value 65535 is better than allowed 0"
and draws nothing (`s2-c-logcat-gles.txt`, `s2-c-debug-launch.png`, black):
`Gpu::required_device_limits` (`crates/rune/src/render/device.rs:231-253`)
falls back to `Limits::downlevel_defaults()` at most, which needs compute;
the emulator's GLES has none. Smallest upstream change: fall back to
`Limits::downlevel_webgl2_defaults()` when the adapter reports no compute,
and let the Android host choose the backend (`Backends::from_env()` or
`with_env()` in `render/device.rs:434` and `:522`; Rune's only input today is
`WGPU_ADAPTER_NAME`, `crates/rune-gpu/src/pick.rs:121`).

Fix applied: `build.sh` builds debug with
`--config 'profile.dev.package.wgpu-types.debug-assertions=false'`, which
removes `InstanceFlags::DEBUG` and nothing else; every other crate keeps debug
assertions, and release is unchanged. Result (`s3-logcat-debug.txt`):
"gpu Auto (debug native true ...)", "rune: GPU "SwiftShader Device
(Subzero)" (wgpu; Vulkan, Cpu)", the process alive (`s3-c-pid.txt`), the view
drawn (`s3-c-debug.png`) and the tree populated (`s3-c-tree-debug.xml`). The
host still accepts `adb shell setprop debug.systemprompt.ui.gpu gles|auto|<name>`
to pin an adapter on a phone.

### (d) Predictive back: does not work at the pin

Rune's activity registers a plain `OnBackInvokedCallback`
(`crates/rune/android/src/main/java/dev/rune/RuneActivity.kt:76-87`), not an
`OnBackAnimationCallback`, and the only native entry is `nativeBack(): Boolean`
(`RuneView.kt:798` and `:851`, `crates/rune/src/platform/android/host.rs`
`native_back`), routed as `Key::Escape`. There is no progress, edge or cancel
path into Rust, so no view can draw the preview. The spike's
`OnBackAnimationCallback` (manifest `enableOnBackInvokedCallback="true"`)
receives the system's calls: `s3-logcat-release.txt` has "SpikeBack: started
edge=2 progress=0.0" then "invoked, rune consumed=false" for a back on the
detail page. This AVD runs three-button navigation and the gestural overlay
did not apply, so a progress stream from a real swipe was not observed here.
Smallest upstream change: register `OnBackAnimationCallback` on API 34 and
later, forward `onBackStarted/Progressed/Cancelled` as a native
`nativeBackProgress(phase, progress, edge)`, and expose it to views (a
`Cx::back_progress()` or an `El::on_back_gesture` handler). Rune also
reports back as unconsumed on the detail page unless the view handles Escape.

### (e) Drag-driven matched return: does not work at the pin; fallback built

`El::matched` (`crates/rune/src/el/motion.rs:296`) takes only an id. The
flight's curve is chosen once, at the commit that unmounts one side
(`crates/rune/src/runtime/motion/flights.rs:355-361`: `matched_motion`, then
`Tx::motion`, then the element's spring), and runs on the scene's own clock;
nothing sets its progress. `Tx::motion` takes a `Spring` (duration, bounce)
with no initial velocity (`crates/rune/src/el/tx.rs:380`), and `Drag`
carries travel but no time or velocity (`crates/rune/src/el/handlers.rs:247-274`).
Velocity is inherited only when a flight is retargeted mid-flight
(`flights.rs:383`, `sample_velocity`). Missing API: a matched flight driven by
a progress value (`Tx::matched_progress(id, p)` or an interactive transition
handle) and a release with velocity.

Fallback built (`hosts/android/src/detail.rs`): a left-edge `on_edge_drag`
on the root moves the detail page under the finger (`El::offset`, instant
while held); a release past a third of the width, or faster than 800 pt/s
(measured from the wall clock between samples), closes the page, and the card
flies home to the row on the theme's reflow spring, or on its quicker control
spring after a fling (the motion-token gate keeps springs in the theme, and
Rune takes no release velocity); a short release springs the page back. The
device runs below used an earlier version that shortened a literal spring by
the release speed; only the spring choice changed since, which the host tests
cover. Host tests
cover the release rules and, through Rune's headless runtime, the whole path:
open from the row, drag 250 pt from the edge, release, `matched_handovers()`
non-empty. On the device the `input swipe` from the left edge closed the
detail (`s1-e-tree-detail.xml` then `s1-e-tree-after-swipe.xml`); the held
`input motionevent` sequence of the final session did not register as an edge
drag, so no screenshot shows the page mid-drag. Also observed: two seconds
after opening, the detail is still drawn half-crossfaded until the next input
(`s1-e-detail.png`, `s3-e-detail.png`); the transition stalls on this
emulator, cause not established.

### (f) Haptics and reduce motion

`Tx::haptic`: works, proven. `dumpsys vibrator_manager` (`s1-f-vibrator.txt`)
lists two finished effects from `io.systemprompt.ui.spike`, "performHapticFeedback(constant=26)"
for the row's `Haptic::Selection` and "(constant=1)" (`VIRTUAL_KEY`) for
`Haptic::Impact(Light)` on the edge-swipe close.

Reduce motion: does not work at the pin. `crates/rune/src/platform/preferences.rs:477-478`
returns `false` for every target but macOS, Windows and Linux, and nothing in
`platform/android` calls `set_system_reduced_motion`. With
`animator_duration_scale 0` a cold launch logs "reduced motion: rune false,
device Some(true), applied true" (`s3-logcat-motion.txt`): Rune said false;
the host workaround (`SpikeActivity` reports `ValueAnimator.areAnimatorsEnabled()`,
the view sets `Cx::reduced_motion(true)`) applied it. Live change does not
follow even with the workaround: on resume the activity reports the new value
but the view does not run again, so the commit keeps the old one. Smallest
upstream change: read `Settings.Global.ANIMATOR_DURATION_SCALE` (or
`ValueAnimator.areAnimatorsEnabled()`) in `RuneView` on attach and resume and
pass it to `set_system_reduced_motion` through a native call, redrawing on
change.

### (g) Cold start and native library size

`am start -W` `TotalTime` (the activity's first frame; Rune's surface can
draw a frame later), three cold starts each:

| Build | Warm emulator (`s1-out.txt`) | Just after a cold boot (`s3-out.txt`) |
|-------|------------------|------------------|
| release | 365, 501, 417 ms | 1261, 1769, 1321 ms |
| debug (Vulkan, wgpu-types without debug assertions) | not run | 684, 908, 1076 ms |

The `s2` debug times (431, 443, 416 ms) are from the GLES attempt that drew
nothing and are not comparable.

Native library (`sizes.txt`):

| ABI | Profile | Unstripped | Packaged |
|-----|---------|-----------|----------|
| arm64-v8a | release | 36,460,152 B | 27,288,272 B |
| arm64-v8a | debug | 128,731,160 B | 58,447,672 B |
| x86_64 | release | 36,826,936 B | 30,116,928 B |
| x86_64 | debug | 129,405,280 B | 67,983,400 B |

### Rune limitations found (pinned rev 7b4354b)

| Limitation | Where | Workaround here |
|-----------|-------|-----------------|
| Tree only after a client asks | `crates/rune/src/a11y/mod.rs:118-123` | activity primes it |
| No backend choice on Android, no `with_env()` | `crates/rune/src/render/device.rs:434`, `:522` | none needed after the build fix |
| GLES adapter without compute gets no device | `crates/rune/src/render/device.rs:231-253` | none (stay on Vulkan) |
| No predictive back progress | `crates/rune/android/src/main/java/dev/rune/RuneActivity.kt:76-87`, `RuneView.kt:851` | none possible from the host |
| Matched flight not drivable by a gesture | `crates/rune/src/runtime/motion/flights.rs:355-361`, `el/tx.rs:380`, `el/handlers.rs:247-274` | drag the page, fly on release |
| Reduce motion never read on Android | `crates/rune/src/platform/preferences.rs:477-478` | activity reports it, view overrides (launch only) |

### The Android build break: ui-views and core's engine

The phone must depend on `systemprompt-ui-views`, and today ui-views does not
build for Android. The path (`cargo tree -p systemprompt-ui-views --target
x86_64-linux-android -i systemprompt-engine -e normal`):

```
systemprompt-engine v0.87.0 (core rev 1f915d56)
├── systemprompt-harness v0.87.0
│   └── systemprompt-ui-views v0.70.0
└── systemprompt-ui-views v0.70.0
```

`cargo check -p systemprompt-ui-views --target x86_64-linux-android` fails in
the engine with 8 errors, all of one kind (log:
`/var/www/html/lanes/evidence-m/f5-a0/ui-views-android-check.log`):

```
error[E0433]: cannot find type `Host` in this scope
  --> crates/domain/engine/src/tools/shell/platform/mod.rs:74:5
```

Each of the engine's platform modules (`tools/shell/platform`,
`tools/platform`, `config/permission/platform`, `lsp/platform`,
`mcp/transport/platform`, `workspace/platform`) picks `Host` with
`#[cfg(target_os = "linux")]`, `"macos"` or `windows`; Android is
`target_os = "android"`, so no `Host` exists. ui-views uses only
`systemprompt_engine::store` and `systemprompt_harness::client`.

What would have to change, smallest first: in core, gate the engine's
tool, LSP, MCP-transport and workspace modules (everything with a `platform`
module) behind a feature the UI workspace leaves off, so
`default-features = false` compiles only the store; or map Android to the
Linux host in each `platform/mod.rs` (`#[cfg(any(target_os = "linux",
target_os = "android"))]`), which compiles but ships desktop process and
shell code to the phone. Until then the spike host links ui-components
directly (commit 552f1549), which is not enough for a ported screen.

### Follow-ups: keyboard pixels, the stalled transition, live reduce motion

Sessions `s4-followup.sh` and `s5-cause.sh` in the evidence directory.

**Keyboard pixels: not a capture difference, not a Rune z-order problem; this AVD's keyboard draws nothing in any app.**
- The Compose capture tour (`scripts/mobile/android-screenshots.sh`) calls
  `hide_keyboard` (KEYCODE_BACK while `mInputShown=true`) before every
  `exec-out screencap -p`, so its `chat.composer--keyboard--*.png` shots show
  the composer lifted and no keyboard. Same capture method as here.
- With the keyboard up over the spike (`s4-b-surfaceflinger.txt`, `s4-b-layers.txt`):
  the Rune surface is `SurfaceView[...SpikeActivity]` at `z=-2` relative to
  the app window (below it, the default; Rune's Kotlin sets no
  `setZOrderOnTop` or `setZOrderMediaOverlay` anywhere under
  `crates/rune/android/src/main/java/dev/rune/`), and the IME is its own
  window, `InputMethod#79`, above the app. SurfaceFlinger lists it as
  "invisible reason=nothing to draw": LatinIME never posted a buffer.
- The same in Settings' own search `EditText` (`s5-b-settings-ime.txt`):
  `mInputShown=true`, `InputMethod#72` "nothing to draw". The keyboard does
  not draw on this AVD in any app, so no screenshot here can show it.
- Verdict for (b): the layout half is proven (field and button above the
  keyboard's inset); keyboard and view together in one picture is NOT shown
  and cannot be on this AVD. Nothing in Rune's surface setup would hide a
  drawn keyboard (the IME window sits above the app window that holds the
  SurfaceView). It needs a phone or an AVD whose LatinIME draws.

**The transition does not stall; the emulator presents about one frame a second.**
- No input after the tap: the screencap sequence (`s4-e-seq-01.png` to
  `-30.png`, times in `s4-e-seq-times.txt`; and `s5-e-seq-*`) goes from the
  list through the cross-fade (`s4-e-seq-09.png`) to the settled detail
  (`s4-e-seq-12.png` onward) and stays there.
- `dumpsys SurfaceFlinger --latency` on the Rune layer (`s5-e-latency.txt`):
  7 presents in 6.2 s, 0.7 to 1.4 s apart. Rune kept requesting frames until
  the motion settled (the frame loop re-arms; it is not waiting for input).
  `screenrecord` caught 2 frames in 9.5 s (`s4-e-detail.mp4`).
- Cause: each Rune frame is rendered on the CPU by SwiftShader Vulkan
  (`-gpu swiftshader_indirect`) at 1080 x 2400 while the host's load average
  was 12 to 44 on 24 cores (`s5-load.txt`); the time-based motion finishes on
  time but only one or two of its frames are drawn, so a capture between
  presents shows a half-faded frame. The earlier "until the next input" was a
  capture between two slow presents, not a stopped loop.
- Not a host fault and not a Rune fault found; nothing to fix in the host.
  A smooth frame sequence needs a GPU-backed emulator or a phone. Not done
  here: the comparison against a plain spring and the kit's toast and switch
  under the same load (same renderer, so it would show the same rate); the
  system-shade recording for comparison failed to finalise
  (`s5-shade.mp4`, no moov atom).

**Reduce motion on resume: followed live.**
- `SpikeActivity.onResume` sends `ValueAnimator.areAnimatorsEnabled()` to
  `nativeReducedMotion` (exported by the host under its JNI name), which
  updates the app state through Rune's `AppHandle::update_if`, so the view
  runs again. `s4-logcat.txt`: with the app in the background,
  `animator_duration_scale 0` then resume gives "resume reported reduced
  motion true" and "reduced motion: rune false, device Some(true), applied
  true"; back to 1 then resume gives "applied false". No cold start.

**Emulator configuration tried for the keyboard (session `s6-gpu.sh`): none makes it draw.**
- AVD config already has `hw.keyboard=no`; `show_ime_with_hard_keyboard` is 1;
  LatinIME (AOSP) is the only input method, enabled and default, with the
  en-US subtype selected. Nothing to change there; there is no other IME to try.
- The IME window is `HAS_DRAWN` and shown with a 775 px frame, yet its
  SurfaceFlinger layer stays "nothing to draw".
- One boot each with `-gpu swangle_indirect`, `swiftshader`, `swangle` and
  `guest` (through a copy of emu.sh with the flag overridden, not an edit):
  the same "nothing to draw" every time (`s6-*-ime.txt`); under `swangle` the
  whole capture is black (`s6-swangle-settings-keyboard.png`).
- The emulator was restarted with its default (`-gpu swiftshader_indirect`) and
  the AVD config is unchanged. (b) stays open for a real phone.
