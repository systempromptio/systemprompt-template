//! The window frame: the title bar across the top, and under it the sidebar
//! beside the main area, or the sign-in gate over both. Core models no window
//! geometry: restoring size and position is the host's, from the platform.

use systemprompt_harness::client::screen::frame::FrameModel;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::size::SizeClass;

/// The frame's parts, each already drawn by its own view.
pub struct FrameParts {
    pub titlebar: El,
    pub sidebar: El,
    pub main: El,
    pub gate: Option<El>,
}

pub fn frame<K>(t: &Tokens, model: &FrameModel<K>, size: SizeClass, parts: FrameParts) -> El {
    let main = col()
        .key("main")
        .role("main")
        .grow(1.0)
        .shrink()
        .min_w(t.layout.space.none)
        .h_full()
        .child(parts.main);
    let body = row()
        .key("body")
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(t.layout.space.none);
    let body = match (model.gated, parts.gate) {
        (true, Some(gate)) => body.child(col().key("gate").w_full().h_full().child(gate)),
        // Why: on a compact window an open sidebar takes the whole width, as a
        // phone's list does over its detail.
        _ if size.is_compact() && model.sidebar_open => body.child(parts.sidebar),
        _ => body.child(parts.sidebar).child(main),
    };
    col()
        .key("frame")
        .w_full()
        .h_full()
        .fill(t.kit.c.page)
        .child(parts.titlebar)
        .child(body)
}
