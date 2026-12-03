# Android host

The Rust side of the one Android app (`io.systemprompt.mobile`): a `cdylib`
named `systemprompt_ui_android`, the only native library the APK carries.
It holds three things:

- the phone shell, `systemprompt-ui-phone` (`extensions/ui/crates/ui-phone`),
  the same shell the iOS host draws, mounted from its own spec
  (`systemprompt_ui_phone::spec()`) behind Rune's Android entry
  (`rune::android_main!`). System Back arrives as Escape, which the shell's
  `on_key` pops the route stack with;
- the binding library `systemprompt-mobile-app` (`extensions/mobile/core`),
  linked in as a Rust library, so the UniFFI surface the Kotlin calls and the
  shell share one copy of the shared state: the one `App` Kotlin opens;
- the seams between them (`lib.rs`, `live.rs`, `launch.rs`, `device.rs`,
  `motion.rs`).

## How the shell is mounted

| Seam | What the host does |
|---|---|
| Setup | Keeps the waker and applies the reduce-motion setting the activity put in the environment, then runs the shell's own setup |
| Poll | Each frame: replaces the placeholder state with a live one once the app is open (`live::attach`), takes the activity's events into the state (`live::receive`), hands queued addresses and haptics to Rune (`device::flush`), then runs the shell's own poll; a change in any is a change |
| View | The shell's view as it is; its root reports the surface's size to `PhoneState::set_viewport` from its layout (the spec's 390x844 is for desktop pictures) |
| Safe area, keyboard | Rune's Android platform sets both on the runtime; the shell reads them from `Cx`. The keyboard's motion is Android's IME duration (`PhoneState::set_keyboard_duration`) |
| Reduce motion | `motion.rs`: the activity's `nativeReducedMotion` on every resume lands in `PhoneState::set_reduced_motion` |

The live state is a `systemprompt_ui_phone::Client` over the `App` the
binding library holds (`systemprompt_mobile_app::phone::app()`), with the
sign-in options the Kotlin side recorded (`set_sign_in_options`: the
redirect, the device name, a managed lock). Until both are there, the poll
asks again a moment later. The client owns the process's one sign-in machine
(it restores the last instance from the sealed store itself); Kotlin opens
none. The client is kept for the process: an activity made again gets a new
state around the same client (`PhoneState::resume`), which replays the
current snapshots, so no second sign-in or set of watches is opened. The
activity's events (the browser sign-in's redirect, a launch sign-in, a
scanned pairing code, a refused camera, dictation, a push token, the
notification permission, a notification's route) wait in the binding library
until the live state sets its sink, then arrive in order.

The `PhoneServices` calls arrive on Rune's thread or the client's runtime
threads, never Android's main thread; `HostServices` posts each to the main
thread.

## The device

`AndroidDevice` (`device.rs`) is the shell's `DevicePlatform`:

| Service | Where it goes |
|---|---|
| Pairing scan, dictation, push token, notification permission and settings | The activity's `HostServices`, through the binding library's `PhoneServices` |
| Opening an address | Rune's `Tx::open_url` on the next frame (`Intent.ACTION_VIEW`) |
| Haptics | Rune's `Tx::haptic` on the next frame (`View.performHapticFeedback`) |
| Kept values (`systemprompt.instance`, `systemprompt.settings`) | Sealed under a Keystore key of the shell's own in core's sealed-file store (`systemprompt_mobile::platform::DeviceSlice`); never in the clear |

The credential itself is in core's own vault, opened by the `App`.

## What the host does that Rune does not at its pin

| Concern | How |
|---|---|
| Reduce motion | The activity puts the device's setting in `SYSTEMPROMPT_UI_REDUCED_MOTION` before the view is made and sends it on every resume (`nativeReducedMotion`) |
| Font scale | The activity puts `Configuration.fontScale` in `RUNE_TEXT_SCALE` before the view is made; a change makes the activity again |
| GPU adapter | `gpu.rs`: Rune's pick, or the adapter the `debug.systemprompt.ui.gpu` property names |
| Accessibility at launch | The activity asks for the root node after the first frames and has Rune draw again until the tree is built |

## Accessibility is the handle

Rune at its pin sends no element key or resource id to Android, so on the
device an accessible label is the only way a test, the tour or TalkBack finds
anything. The shell labels what it draws; its destinations are listed in
`ui-phone/src/destinations.tsv`.

## Debug launch arguments

Debug builds only (`src/debug`'s `readLaunchArguments`; the release reader
ignores every one), passed as `--es` string extras: `debug.instance`,
`debug.pairing_code`, `debug.locked_instance`, `debug.app_version`,
`debug.path=pairing` and `debug.trust_first_key=true`. They reach the
shell's own sign-in, not a second one: the locked instance is the managed
lock in the recorded sign-in options, the version is the `AppFacts` the app
is opened with, and the instance, path and code are sent once per process
through `launch_sign_in`, which `launch.rs` turns into the intents a
person's presses send (the address, the pairing path, the code), each when
the sign-in shows the step it answers. Trusting the first key stays in
Kotlin, over the shared `App`'s session.
