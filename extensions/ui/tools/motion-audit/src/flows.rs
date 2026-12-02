//! The flows the audit runs: the hello view the desktop tour checks,
//!
//! a dialog opened and closed over a page, the two long lists U4 names, a
//! 10,000-row transcript and a 5,000-row sidebar, each scrolled a page at a
//! time, and the frame's and the conversation's flows over the desktop host
//! (`frame_flows`, `talk_flows`).
//!
//! Every one is held to the only motion allowed; none exists to show a flight.

use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::theme::rune::{Cx, El, GrowthSpec, ScrollSpec, Tx, col, text};
use systemprompt_ui_components::theme::rune_kit::{Button, root};
use systemprompt_ui_components::theme::{Tokens, current};
use systemprompt_ui_tour::cell::COMPACT;
use systemprompt_ui_views::hello;

use crate::flow::{Act, Audit, Flow, Reversible};
use crate::{frame_flows as f, talk_flows as t};

pub const TRANSCRIPT_ROWS: usize = 10_000;
pub const SIDEBAR_ROWS: usize = 5_000;
const DESKTOP: (f32, f32) = (720.0, 480.0);

fn tokens(cx: &Cx<impl Sized>) -> &'static Tokens {
    current().tokens(cx.system_dark())
}

pub static HELLO: Flow<hello::State> = Flow {
    id: "hello",
    purpose: "The hello view loads and rests",
    seed: hello::State::default,
    view: hello::view,
    viewport: hello::SIZE,
    acts: &[],
    transitions: &[],
};

/// The dialog flow's state: whether the dialog is open.
#[derive(Debug, Default, Clone, Copy)]
pub struct Confirm {
    pub open: bool,
}

const fn open(s: &mut Confirm) {
    s.open = true;
}

const fn close(s: &mut Confirm) {
    s.open = false;
}

fn confirm(s: &Confirm, cx: &mut Cx<Confirm>) -> El {
    let t = tokens(cx);
    let mut layer = Vec::new();
    Dialog::new("confirm", "Delete session")
        .description("Its transcript is removed from this machine.")
        .open(s.open)
        .close_label("Close")
        .on_close(close)
        .action(DialogAction::new("cancel", "Cancel").on_press(close))
        .action(
            DialogAction::new("delete", "Delete")
                .kind(ActionKind::Danger)
                .on_press(close),
        )
        .build(t, &mut layer);
    let trigger = Button::new("Delete session".to_owned())
        .build(&t.kit)
        .key("trigger");
    let page = col()
        .w_full()
        .h_full()
        .center()
        .fill(t.kit.c.page)
        .child(trigger);
    root(page, layer)
}

pub static DIALOG: Flow<Confirm> = Flow {
    id: "dialog",
    purpose: "A dialog fades in over a page and out again",
    seed: Confirm::default,
    view: confirm,
    viewport: DESKTOP,
    acts: &[Act::Intent(open), Act::Intent(close)],
    transitions: &[Reversible {
        name: "dialog",
        forward: open,
        back: close,
    }],
};

/// A long list's state: how many rows it holds.
#[derive(Debug, Clone, Copy)]
pub struct Rows {
    pub count: usize,
}

#[expect(clippy::needless_pass_by_ref_mut, reason = "a Rune view signature")]
fn rows(s: &Rows, cx: &mut Cx<Rows>, key: &'static str, height: f32) -> El {
    let t = tokens(cx);
    let list = col()
        .key("rows")
        .w_full()
        .growth(GrowthSpec::default())
        .virtual_rows(
            s.count,
            height,
            |_: &Rows, i| i.to_string().into(),
            move |_: &Rows, i| {
                text(format!("Row {i}"))
                    .font(t.kit.ty.ui)
                    .color(t.kit.c.text_base)
                    .px(t.layout.space.md)
                    .h(height)
            },
        )
        .virtual_rows_version(s.count);
    col()
        .key(key)
        .w_full()
        .h_full()
        .fill(t.kit.c.page)
        .scroll(ScrollSpec::default())
        .child(list)
}

fn transcript(s: &Rows, cx: &mut Cx<Rows>) -> El {
    let tall = tokens(cx).layout.row_tall * 2.0;
    rows(s, cx, "transcript", tall)
}

fn sidebar(s: &Rows, cx: &mut Cx<Rows>) -> El {
    let row = tokens(cx).layout.row_tall;
    rows(s, cx, "sidebar", row)
}

const fn transcript_rows() -> Rows {
    Rows {
        count: TRANSCRIPT_ROWS,
    }
}

const fn sidebar_rows() -> Rows {
    Rows {
        count: SIDEBAR_ROWS,
    }
}

// Why: a page at a time, as the page keys scroll, three down and one back.
// A glide across thousands of rows covers them in a frame by design and is
// not a scroll a person makes.
pub static TRANSCRIPT: Flow<Rows> = Flow {
    id: "transcript-10000",
    purpose: "A 10,000-row transcript paged down three times and back once",
    seed: transcript_rows,
    view: transcript,
    viewport: COMPACT,
    acts: &[
        Act::Scroll(|tx: &mut Tx| tx.scroll_page("transcript", 1)),
        Act::Scroll(|tx: &mut Tx| tx.scroll_page("transcript", 1)),
        Act::Scroll(|tx: &mut Tx| tx.scroll_page("transcript", 1)),
        Act::Scroll(|tx: &mut Tx| tx.scroll_page("transcript", -1)),
    ],
    transitions: &[],
};

pub static SIDEBAR: Flow<Rows> = Flow {
    id: "sidebar-5000",
    purpose: "A 5,000-row sidebar paged down three times and back once",
    seed: sidebar_rows,
    view: sidebar,
    viewport: COMPACT,
    acts: &[
        Act::Scroll(|tx: &mut Tx| tx.scroll_page("sidebar", 1)),
        Act::Scroll(|tx: &mut Tx| tx.scroll_page("sidebar", 1)),
        Act::Scroll(|tx: &mut Tx| tx.scroll_page("sidebar", 1)),
        Act::Scroll(|tx: &mut Tx| tx.scroll_page("sidebar", -1)),
    ],
    transitions: &[],
};

pub fn all() -> Vec<&'static dyn Audit> {
    vec![
        &HELLO,
        &DIALOG,
        &TRANSCRIPT,
        &SIDEBAR,
        &f::SIDEBAR_COLLAPSE,
        &f::DRAWER,
        &f::PANE_COMPACT,
        &f::PANE_OVERLAY,
        &f::PANE_DOCKED,
        &f::COLUMNS_RESIZE,
        &t::STREAM_REVEAL,
        &t::TOOL_EXPAND,
        &t::APPROVAL_RESOLVE,
    ]
}
