# Spike: a system web view inside a Rune window

## What was read

- Rune (pin `7b4354b`, and the fork `d0f056a`): `App::on_window(|&WindowHandle|)` (`crates/rune/src/app/hooks.rs:287`) gives each window as it opens; `WindowHandle::with_raw_handle` (`crates/rune/src/window/handle.rs:382`) lends winit's `raw_window_handle::WindowHandle` (HWND, NSView, X11 window or Wayland surface), and `rune::raw_window_handle` is re-exported (`lib.rs:549`).
- wry 0.57.2: `WebViewBuilder::build_as_child(&impl HasWindowHandle)` with `with_bounds(Rect)`, `WebView::set_bounds`, `set_visible`, `with_html`, `with_navigation_handler`, `with_ipc_handler`, `with_initialization_script`, `evaluate_script`. Its docs (`src/lib.rs:1558`): on Linux a child web view is supported on X11 only, and WebKitGTK needs GTK initialised and its main context pumped.

## How to run

```sh
cd extensions/ui/spikes
cargo run --offline -p spike-webview
```

Add `"webview"` to `members` in `extensions/ui/spikes/Cargo.toml` first. Windows needs the WebView2 runtime (present on Windows 10/11); macOS needs nothing.

## What to look for

1. A page (heading "Inside the pane") at 40,60 logical, 400 by 240, over Rune's background, and Rune's text line above it still drawn.
2. Resize the window and move it between a 100% and a 200% display: the pane keeps its logical place and size.
3. Click in the page: the terminal prints `ipc: click`.
4. Rune's own overlays (a menu, a popover) cannot draw over the pane: a native child is always above the GPU surface. Note whether this holds.
5. Keyboard focus: click the page, type, then click Rune's area and check focus returns to Rune.

## Per platform

- Windows (WebView2, HWND child): expected to work; only a run proves z-order, DPI and focus hand-back.
- macOS (WKWebView as an NSView subview): expected to work; a run must check the layer above Rune's Metal layer and the flipped coordinates.
- Linux X11: needs `gtk::init()` and `gtk::main_iteration_do(false)` from Rune's loop; Rune offers no hook to pump GLib, so this spike does not cover Linux.
- Linux Wayland: wry cannot host a child web view in a non-GTK window. Not possible as Rune stands.
