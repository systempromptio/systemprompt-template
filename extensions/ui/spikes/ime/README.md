# Spike: text input and input methods

Rune checkout at the pin: `~/.cargo/git/checkouts/rune-c9b805e9ed8a3730/7b4354b/` (rev `7b4354bbbab514357c23e9eee29f9aa67cadac09`). Paths below are relative to it.

## What was tried

`spike-ime` is one single-line `text_input` with a line under it showing the field's open composition (`TextEdit::preedit()`) and another showing the committed text. Four headless tests drive the events a platform host delivers, through `Runtime::ime`: a Japanese conversion (growing preedits, then a commit), a Korean preedit cancelled by an empty preedit, a composition finished by a blur (`Runtime::finish_composition`), and the field's accessibility name.

## How to run

```sh
cd extensions/ui/spikes
export CARGO_BUILD_JOBS=6
cargo test --offline -p spike-ime       # headless assertions
cargo run --offline -p spike-ime        # a real window
```

The spikes are a nested workspace (`extensions/ui/spikes/Cargo.toml`), not members of `extensions/ui`, so the main check never compiles them. Linking needs `libxkbcommon.so` (package `libxkbcommon-dev`); on a machine without it, extract the Ubuntu packages with `apt-get download libxkbcommon0 libxkbcommon-dev` and `dpkg-deb -x`, then set `LIBRARY_PATH` and `LD_LIBRARY_PATH` to the extracted `usr/lib/x86_64-linux-gnu`.


## What the source shows

- One event type for every system: `rune::Ime` (`crates/rune-edit/src/ime.rs:13`) with `Preedit(text, cursor, clauses)`, `Commit`, `Select` (reconversion), `Enabled` and `Disabled`. A focused `text_input` takes them; an app-drawn editor takes them through `App::on_ime` (`crates/rune/src/app/hooks.rs:94-105`).
- Desktop hosts translate winit's `WindowEvent::Ime` (`crates/rune/src/window/host/events.rs:778`) in `crates/rune/src/input/host_events.rs:644-659`. The input method is switched on only while a non-secure field has focus, and the caret rectangle is sent with `set_ime_cursor_area` only when it changes (`ImeSync::step`, `host_events.rs:617-640`, applied at `:738-751`). A password field never enables the input method.
- Linux X11: the vendored winit (`vendor/winit/src/platform_impl/linux/x11/ime/`) opens an XIM connection; `input_method.rs:159-200` reads `XIM_SERVERS` from the root window (the `@im=ibus` / `@im=fcitx` servers) and prefers the preedit-callback style (`input_method.rs:90`). Preedit arrives in `x11/event_processor.rs:110-118`. No clauses on X11.
- Linux Wayland: `zwp_text_input_v3` in `vendor/winit/src/platform_impl/linux/wayland/seat/text_input/mod.rs:103` (preedit string with cursor). IBus and Fcitx 5 both serve text-input-v3 through the compositor; on Wayland there is no XIM path. Rune's own layer-shell overlays have their own text-input client (`crates/rune/src/platform/layer_shell/text_input.rs`).
- Windows: winit's IMM32 handling plus Rune's subclass in `crates/rune/src/platform/ime/windows.rs` reads clauses (`read_clauses`, :144), answers reconversion (`reconvert_string`, :168) and cancels the system composition when Rune ends one itself (`sync`, :53). Rune's winit patch (`vendor/winit.patch`, around `ime_composing`) stops `WM_CHAR` from typing a character twice during composition.
- macOS: `crates/rune/src/platform/ime/macos.rs` swizzles `WinitView`'s `keyDown:` and `insertText:replacementRange:` (:54-140) so text an input method inserts without marked text is not lost; the winit patch adds `ime_text` for `selectedRange`, clauses from `setMarkedText:` and reconversion.
- Android has its own `InputConnection` bridge (`crates/rune/src/platform/android/ime_window.rs`, `crates/rune/android/src/main/java/dev/rune/RuneInputConnection.kt`); see `docs/ui/phone-hosts.md`.

## What works (exercised here)

- `cargo test -p spike-ime`: 4 of 4 pass. Preedit is held outside the text, a commit replaces it once, an empty preedit cancels, a blur keeps what was shown.
- `cargo run -p spike-ime` opened a window on this machine's WSLg Wayland compositor and stayed up (killed after 6 s; Rune fell back to its CPU renderer, no GPU device). Under X11 (`WAYLAND_DISPLAY` unset) the window did not open: "Failed to open connection to X server" (WSLg's XWayland socket refused it).

## What could not be exercised

- No input method is installed here (no IBus, no Fcitx, no Xvfb, no root), so no real composition reached the window. The tests feed the same `Ime` values the hosts produce; the translation from XIM, text-input-v3, IMM32 and NSTextInputClient into those values is read from source, not run.
- Headless `--snap` and `--tree` need a GPU adapter ("no GPU adapter ... vulkan drivers/libraries could not be loaded"); they run in the lavapipe container from lane F0-B2.

## Needs a real machine or a person

1. Linux X11 with IBus (Mozc or Anthy) and with Fcitx 5: type 日本 and 中文 into the field; check the candidate window sits at the caret.
2. Linux Wayland (GNOME and KDE) with the same input methods.
3. Windows 11 with the Microsoft Japanese IME and Pinyin: composition, clause underline, reconversion.
4. macOS with Kotoeri and Pinyin, plus ⌥E E (dead key) and the emoji picker.

## If it fails

Text entry with an input method blocks F3 (the desktop harness on Rune), and F5 for Android.
