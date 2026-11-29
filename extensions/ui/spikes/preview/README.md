# Spike: the preview pane without a web view

Rune checkout at the pin: `~/.cargo/git/checkouts/rune-c9b805e9ed8a3730/7b4354b/` (rev `7b4354bbbab514357c23e9eee29f9aa67cadac09`). Paths below are relative to it.

## Decision this follows

F-D6: the preview opens in the system browser; there is no embedded web view. Rune at the pin has no web view widget (no web view crate in `crates/rune/Cargo.toml`).

## What was tried

`spike-preview` is the pane as it would sit in-window: a heading, the URL being previewed as text, an "Open in browser" button, and a status line. The button calls `Tx::open_url_then`; the status shows "Not opened yet", "Opened in your browser", or the error with a prompt to copy the address. One headless test presses the button and asserts the request through `Runtime::take_url_requests()`.

## How to run

```sh
cd extensions/ui/spikes
export CARGO_BUILD_JOBS=6
cargo test --offline -p spike-preview       # headless assertions
cargo run --offline -p spike-preview        # a real window
```

The spikes are a nested workspace (`extensions/ui/spikes/Cargo.toml`), not members of `extensions/ui`, so the main check never compiles them. Linking needs `libxkbcommon.so` (package `libxkbcommon-dev`); on a machine without it, extract the Ubuntu packages with `apt-get download libxkbcommon0 libxkbcommon-dev` and `dpkg-deb -x`, then set `LIBRARY_PATH` and `LD_LIBRARY_PATH` to the extracted `usr/lib/x86_64-linux-gnu`.


## What the source shows (`crates/rune/src/open_url.rs`)

- `Tx::open_url` (`crates/rune/src/el/tx/window.rs:225`) and `Tx::open_url_then` (`open_url.rs:100`) check the link in the handler: only `http:`, `https:` and `mailto:`; anything else is `OpenUrlError::UnsupportedScheme` (`open_url.rs:1-11`). The open runs after the frame.
- Per system: macOS `NSWorkspace openURL:` (`open_url.rs:275-280`), Windows `ShellExecuteW` (`:326-330`), Linux `xdg-open` (`:338-339`), Android `Intent.ACTION_VIEW` from `RuneView`, web a new tab (`platform/web.rs:60`).
- What the result means differs (`open_url.rs:80-87`): macOS, Windows and Android say whether a handler opened it; Linux only whether `xdg-open` started. Headless runs record the link and report `Ok(())`.
- Local files are a separate API, `Tx::open_path` (`crates/rune/src/open_path.rs`, portal then `xdg-open` on Linux).

## What the pane shows in-window instead

The previewed address (selectable text), the open button, the last open's outcome, and on failure the address to copy. A loopback dev server (`http://127.0.0.1:...`) passes the scheme check. Nothing of the page itself renders in the window.

## What works (exercised here)

- `cargo test -p spike-preview`: 1 of 1 passes.
- `cargo run -p spike-preview` opened on WSLg Wayland (CPU renderer). The button was not pressed in that window (no input automation here), so no browser was launched.

## Needs a real machine or a person

Press the button on Linux (GNOME, KDE), Windows and macOS and check the default browser opens the URL; on Linux, with no browser configured, check the status still reads "Opened" (the `xdg-open` limit above) and decide whether that is acceptable.

## If it fails

Blocks the preview pane in F3 only; nothing else depends on it.
