//! F0 spike: the preview pane without a web view (F-D6). The pane shows, in-window, what is
//! being previewed (the URL, and what came of the last open) and a button that hands the URL
//! to the system browser through `Tx::open_url_then`. Rune opens it with NSWorkspace on
//! macOS, ShellExecuteW on Windows, xdg-open on Linux and Intent.ACTION_VIEW on Android;
//! headless runs and tests record the request instead (`Runtime::take_url_requests`).

#![forbid(unsafe_code)]

use rune::tok::{self, type_};
use rune::{AppSpec, Cx, El, Tx, col, el, text};

pub const URL: &str = "http://127.0.0.1:8080/";

#[derive(Default)]
pub struct State {
    // Why: None before any open; then what the system said about the last one.
    pub opened: Option<Result<(), String>>,
}

fn status(s: &State) -> String {
    match &s.opened {
        None => "Not opened yet".to_owned(),
        Some(Ok(())) => "Opened in your browser".to_owned(),
        Some(Err(e)) => format!("Could not open it: {e}. Copy the address above."),
    }
}

fn open(s: &mut State, tx: &mut Tx) {
    let asked = tx.open_url_then(URL, |s: &mut State, result, _| {
        s.opened = Some(result.map_err(|e| e.to_string()));
    });
    // Why: a refused link (bad scheme or syntax) never reaches on_result, so say so here.
    if let Err(e) = asked {
        s.opened = Some(Err(e.to_string()));
    }
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = tok::theme(cx.system_dark());
    let button = el()
        .key("open")
        .role("button")
        .label("Open preview in browser")
        .focusable(true)
        .h(36.0)
        .px(16.0)
        .center()
        .radius(8.0)
        .fill(t.control_off)
        .child(text("Open in browser").font(type_::LABEL).color(t.text))
        .on_press_tx(open);
    col()
        .w_full()
        .h_full()
        .padding(24.0)
        .gap(12.0)
        .fill(t.bg)
        .child(text("Preview").role("heading").level(2).font(type_::TITLE).color(t.text))
        .child(text(URL).key("url").font(type_::BODY).color(t.text))
        .child(button)
        .child(text(status(s)).key("status").font(type_::LABEL).color(t.text_secondary))
}

fn main() {
    rune::run(AppSpec::new("Preview spike", (420.0, 220.0), State::default, view));
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    #[test]
    fn the_button_asks_the_system_to_open_the_url() {
        let env = Env { system_dark: false, scale: 2.0 };
        let mut rt = Runtime::new(State::default(), view, (420.0, 220.0), env);
        rt.frame(0.0);
        let (x, y) = rt.find("open").expect("button laid out");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..3 {
            rt.frame(1.0 / 60.0);
        }
        assert_eq!(rt.take_url_requests(), vec![URL.to_owned()]);
        assert_eq!(rt.state.opened, Some(Ok(())), "headless reports Ok once recorded");
    }
}
