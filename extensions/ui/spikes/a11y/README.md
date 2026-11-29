# Spike: the accessibility tree per system

Rune checkout at the pin: `~/.cargo/git/checkouts/rune-c9b805e9ed8a3730/7b4354b/` (rev `7b4354bbbab514357c23e9eee29f9aa67cadac09`). Paths below are relative to it.

## What was tried

`spike-a11y` is a small form: a level-1 heading, a labelled text field, a switch, a Save button and a disabled Delete button. Four headless tests read `Runtime::accessibility_json()` and assert roles, names, the field's value, checked and unchecked after a click, focus after a click, and that the disabled button offers no click action.

## How to run

```sh
cd extensions/ui/spikes
export CARGO_BUILD_JOBS=6
cargo test --offline -p spike-a11y       # headless assertions
cargo run --offline -p spike-a11y        # a real window
```

The spikes are a nested workspace (`extensions/ui/spikes/Cargo.toml`), not members of `extensions/ui`, so the main check never compiles them. Linking needs `libxkbcommon.so` (package `libxkbcommon-dev`); on a machine without it, extract the Ubuntu packages with `apt-get download libxkbcommon0 libxkbcommon-dev` and `dpkg-deb -x`, then set `LIBRARY_PATH` and `LD_LIBRARY_PATH` to the extracted `usr/lib/x86_64-linux-gnu`.


## What the source shows

- One tree, built from the element tree on demand: `Runtime::accessibility_tree()` returns an AccessKit `TreeUpdate` and `Runtime::accessibility_json()` the nested JSON (`crates/rune/src/a11y/tree.rs:511-526`, public at `crates/rune/src/runtime/api.rs:836`). `--tree` writes the same JSON under `"accessibility"`.
- JSON fields per node (`crates/rune/src/a11y/dump.rs:45-181`): `role`, `roleDescription`, `key` (our `.key()`), `name`, `value`, `description`, `placeholder`, `range`, `level`, `position`/`setSize`, table indices, `shortcut`, `url`, relations (`controls`, `owns`, `activeDescendant`), `hasPopup`, `states` (focused, disabled, read-only, required, invalid, modal, checked/unchecked/mixed, expanded/collapsed, selected, live regions), `actions`, `customActions`, `bounds` in window points, `scroll`, `selection` and `children`.
- Element API: `.role()`, `.label()`, `.labelled_by()`, `.description()`, `.checked()`, `.disabled()`, `.expanded()`, `.level()` (`crates/rune/src/el/a11y.rs`), `.focusable()` (`el/focus.rs:194`); `text_input` is a `textbox` and a secure field is marked so (`el/input.rs:236-247`).
- Platform adapters, behind the default `accessibility` feature (`crates/rune/Cargo.toml:116-120`), wired in `crates/rune/src/a11y/mod.rs:42-47`: AT-SPI on Linux through `accesskit_unix` (`a11y/unix.rs`, needs no window handle, starts only when the desktop's accessibility bus is on), UI Automation through `accesskit_windows` (`a11y/windows.rs`), NSAccessibility through `accesskit_macos` (`a11y/macos.rs`), and TalkBack on Android (`platform/android/a11y.rs`). Rune vendors and patches `accesskit_windows`, `accesskit_macos` and `accesskit_atspi_common` (`vendor/`), which is why our workspaces repeat those patches. Nothing is built until an assistive client asks (`a11y/mod.rs:1-5`). There is no iOS adapter.

## What works (exercised here)

- `cargo test -p spike-a11y`: 4 of 4 pass, with no window and no GPU.
- `cargo run -p spike-a11y` opened on WSLg Wayland (CPU renderer) and stayed up. No AT-SPI client was running, so the adapter stayed dormant, as designed.

## What could not be exercised

- No Orca, Narrator or VoiceOver here; no accessibility bus client. `--tree` failed for lack of a GPU adapter; it runs in the lavapipe container (lane F0-B2).

## Needs a real machine or a person

Orca on GNOME (X11 and Wayland), Narrator on Windows 11 and VoiceOver on macOS reading this form: heading, field name and value, switch state as it changes, the disabled button announced as unavailable, focus order with Tab. Accessibility Insights (Windows) and Accessibility Inspector (macOS) can confirm the tree matches the JSON.

## If it fails

The tree is the hard gate for every screen (F-D7), so a wrong tree blocks F1 onward; a missing reader bridge on one system blocks F3 for that system.
