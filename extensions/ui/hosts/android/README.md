# Android host

The Rust side of the one Android app (`io.systemprompt.mobile`): a `cdylib`
named `systemprompt_ui_android`, the only native library the APK carries.
It holds three things:

- the phone shell (`systemprompt_ui_views::phone`) run behind Rune's Android
  entry (`rune::android_main!`), with system Back routed to it as Escape
  (`AppSpec::on_key`) and its host requests carried out each frame
  (`AppSpec::poll`, `feed::perform`);
- the binding library `systemprompt-mobile-app` (`extensions/mobile/core`),
  linked in as a Rust library, so the UniFFI surface the Kotlin calls and the
  shell share one copy of the shared state (one `App`, one `SignIn`);
- the feed (`feed.rs`) that watches the sign-in and the session and hands
  each session state to the shell, and routes the activity's events (a
  scanned pairing code, dictation, a push token, a notification's route).

The Kotlin side is `extensions/mobile/android/app`:
`io.systemprompt.mobile.MainActivity` extends `dev.rune.RuneActivity` and
names this library in its `dev.rune.lib_name` meta-data. It loads the
library once from `MobileApplication` (`NativeLibrary.start`, which also runs
core's platform initialiser: the Keystore sealer and the certificate
verifier), opens the app and the sign-in through the binding library, hands
the platform services to Rust (`HostServices`: the camera's pairing-code
scan, the platform recogniser, the push token), and passes a notification's
route and the browser sign-in's redirect on from every intent. Documents and
photos are Rune's own pickers; the activity sends a pick of images to the
system photo picker.

## What the host does that Rune does not at its pin

| Concern | How |
|---|---|
| Reduce motion | The activity puts the device's setting in `SYSTEMPROMPT_UI_REDUCED_MOTION` before the view is made and sends it on every resume (`nativeReducedMotion`); `motion.rs` applies it |
| Font scale | The activity puts `Configuration.fontScale` in `RUNE_TEXT_SCALE` before the view is made; a change makes the activity again |
| GPU adapter | `gpu.rs`: Rune's pick, or the adapter the `debug.systemprompt.ui.gpu` property names |
| Accessibility at launch | The activity asks for the root node after the first frames and has Rune draw again until the tree is built |

## Accessibility is the handle

Rune at its pin sends no element key or resource id to Android, so on the
device an accessible label is the only way a test, the tour or TalkBack finds
anything. Everything the shell draws carries one (the drawer toggle, each
destination row, the sync state; `ui-views/src/phone/tests.rs` holds that),
and the drawer toggle's label is the `drawer` line of
`ui-views/src/phone/destinations.tsv`, which the tour taps. Each screen ported
onto the shell must expose the instance's own data (titles, summaries,
bodies) as content-desc or text, so the tour can wait for it by its words.

## Debug launch arguments

Debug builds only (`src/debug`'s `readLaunchArguments`; the release reader
ignores every one, held by `LaunchArgumentsReleaseTest`), passed as `--es`
string extras: `debug.instance`, `debug.pairing_code`,
`debug.locked_instance` (passed to core as a managed configuration with that
instance as the default and no other instance allowed), `debug.app_version`,
`debug.path=pairing`, and
`debug.trust_first_key=true`, which accepts the first manifest key the
instance offers (never a changed one) so the tour reaches the shell.

## Motion

None of the host's own. The drawer is the shared frame's; a pushed page
replaces the one under it in place. Section 4 of the native bar
(`documentation/future/frontend/architecture/05-native-feel.md` in core).

## Dependencies owed

The manifests are not this lane's. What this crate and `ui-views/src/phone`
need that they do not yet have:

| Manifest | Dependency | Features | Target |
|---|---|---|---|
| `extensions/ui/hosts/android/Cargo.toml` | `systemprompt-ui-views` (workspace) | `phone` | all |
| `extensions/ui/hosts/android/Cargo.toml` | `systemprompt-mobile-app`, `path = "../../../mobile/core"` | default (the six feature slices) | all |
| `extensions/ui/hosts/android/Cargo.toml` | `systemprompt-screens` (workspace, core's UI pin) | none | all |
| `extensions/ui/crates/ui-views/Cargo.toml` | `systemprompt-screens` (workspace) | none | all (what B1 moves the views onto) |
| `extensions/ui/crates/ui-views/Cargo.toml` | `systemprompt-mobile` (workspace, core's UI pin), optional | none | all |
| `extensions/ui/crates/ui-views/Cargo.toml` | `chrono`, optional | `clock` | all |
| `extensions/ui/crates/ui-views/Cargo.toml` | feature `phone = ["dep:systemprompt-mobile", "dep:chrono"]` | | |
| `extensions/ui/crates/ui-views/src/lib.rs` | `#[cfg(feature = "phone")] pub mod phone;` | | |
| `extensions/ui/Cargo.toml` | `[workspace.dependencies]` entries for `systemprompt-screens` and `systemprompt-mobile` on the same core rev as `extensions/mobile/core` | | |

One core rev for both: `systemprompt-mobile` reaches this library through
`ui-views` and through `systemprompt-mobile-app`, and two revs would link two
copies of its UniFFI scaffolding. `uniffi` must resolve to the binding
library's release (0.33) in this workspace's lockfile.
