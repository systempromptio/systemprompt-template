//! The frame drawn from the host's state: the title bar, the sidebar and the
//! main area (the session header over the open session, or home), with the
//! project switcher as a modal over them.

use systemprompt_harness::client::screen::frame::MainArea;
use systemprompt_ui_views::components::dialog::{Dialog, DialogAction};
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{Cx, El, col, text};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::frame::{
    FrameParts, SizeClass, TitleBarStatus, frame, session_header, sidebar, titlebar,
};

use super::{FrameApp, apply, close_switcher};

const HOME: &str = "Pick a session, or start a new one";
const SWITCH_PROJECT: &str = "Switch project";
const SWITCHER_BODY: &str = "Open another project on this machine";
const CLOSE: &str = "Close";
const CANCEL: &str = "Cancel";

fn main_area(t: &Tokens, app: &FrameApp, size: SizeClass) -> El {
    match &app.frame.main {
        MainArea::Session(id) => col().key("session").w_full().h_full().child(session_header(
            t,
            &app.header,
            id,
            size,
            apply,
        )),
        _ => col().key("home").w_full().h_full().center().child(
            text(HOME)
                .key("home-hint")
                .font(t.kit.ty.ui)
                .color(t.kit.c.text_muted),
        ),
    }
}

fn switcher(t: &Tokens, app: &FrameApp, layer: &mut Vec<El>) {
    Dialog::new("switcher", SWITCH_PROJECT)
        .description(SWITCHER_BODY)
        .open(app.switcher_open)
        .close_label(CLOSE)
        .on_close(close_switcher)
        .action(DialogAction::new("switcher-cancel", CANCEL).on_press(close_switcher))
        .build(t, layer);
}

pub fn view(app: &FrameApp, cx: &mut Cx<FrameApp>) -> El {
    let t = app.tokens(cx.system_dark());
    // Why: the views lay out by size class, read from the frame's own width,
    // so a tour cell's viewport picks it as a window's size would.
    let size = cx
        .layout_with("frame", |r| SizeClass::from_width(r[2]))
        .unwrap_or_default();
    let status = TitleBarStatus {
        instance: app.instance.as_ref(),
        sync: app.sync,
        window_controls: cx.titlebar_inset(),
    };
    let parts = FrameParts {
        titlebar: titlebar(t, &app.titlebar, &status, size, apply),
        sidebar: sidebar(t, &app.sidebar, app.frame.sidebar_open, size, apply),
        main: main_area(t, app, size),
        gate: None,
    };
    let mut layer = Vec::new();
    switcher(t, app, &mut layer);
    root(frame(t, &app.frame, size, parts), layer)
}
