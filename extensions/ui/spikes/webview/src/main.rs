//! Spike: a system web view (WebView2, WKWebView) as a child of a Rune
//! window, placed over a rectangle the layout leaves empty. `cargo run -p
//! spike-webview` opens the window; see README.md for what to look for.

use std::cell::RefCell;

use rune::raw_window_handle::{HandleError, HasWindowHandle, WindowHandle};
use rune::tok::{self, type_};
use rune::{App, AppSpec, Cx, El, col, text};
use wry::dpi::{LogicalPosition, LogicalSize};
use wry::{Rect, WebView, WebViewBuilder};

const PAGE: &str = "<!doctype html><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; script-src 'unsafe-inline'\"><h1 id=a>Inside the pane</h1><p>Select me.</p><script>addEventListener('click', () => window.ipc.postMessage('click'))</script>";

thread_local! {
    static PANE: RefCell<Option<WebView>> = const { RefCell::new(None) };
}

struct Parent<'a>(WindowHandle<'a>);

impl HasWindowHandle for Parent<'_> {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        Ok(self.0)
    }
}

#[derive(Default)]
pub struct State;

fn view(_: &State, cx: &mut Cx<State>) -> El {
    let t = tok::theme(cx.system_dark());
    col().w_full().h_full().fill(t.bg).child(
        text("Rune draws this line; the web view sits below it.")
            .font(type_::LABEL)
            .color(t.text),
    )
}

fn attach(window: &rune::WindowHandle) {
    let built = window.with_raw_handle(|handle| {
        let parent = Parent(handle);
        WebViewBuilder::new()
            .with_html(PAGE)
            .with_bounds(Rect {
                position: LogicalPosition::new(40, 60).into(),
                size: LogicalSize::new(400, 240).into(),
            })
            .with_navigation_handler(|url| url == "about:blank" || url.starts_with("data:"))
            .with_ipc_handler(|message| println!("ipc: {}", message.body()))
            .build_as_child(&parent)
    });
    match built {
        Ok(Ok(pane)) => PANE.with(|slot| *slot.borrow_mut() = Some(pane)),
        Ok(Err(error)) => eprintln!("web view: {error}"),
        Err(error) => eprintln!("window handle: {error}"),
    }
}

fn main() {
    App::new(AppSpec::new(
        "Web view spike",
        (480.0, 340.0),
        State::default,
        view,
    ))
    .on_window(attach)
    .run();
}
