//! The conversation's flows, over the desktop host's own state and view: a
//! streamed reply's rows arriving, a tool row opened, an approval resolved
//! and the first send's flight from the empty session to the dock. Each is
//! reversed part of the way through.

use systemprompt_ui_desktop::frame_app::session::apply_c;
use systemprompt_ui_desktop::frame_app::{FrameApp, apply, seed, seed_talk, talks, view};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::ComposerIntent;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::transcript::{RowRef, TranscriptIntent};

use crate::flow::{Act, Flow, Reversible};
use crate::frame_flows::{DESKTOP, at};

fn streaming() -> FrameApp {
    at(DESKTOP.0, seed_talk::streaming)
}

fn ready() -> FrameApp {
    at(DESKTOP.0, seed_talk::ready)
}

fn approval() -> FrameApp {
    at(DESKTOP.0, seed_talk::approval)
}

const DRAFT: &str = "Fix the failing test";

fn drafted() -> FrameApp {
    let mut app = at(DESKTOP.0, seed::project);
    app.talk.composer.draft = TextEdit::new(DRAFT);
    app
}

fn reveal(s: &mut FrameApp) {
    s.talk.transcript.set_rows(talks::streamed_on().rows);
}

fn unreveal(s: &mut FrameApp) {
    s.talk.transcript.set_rows(talks::streaming().rows);
}

fn toggle_tool(s: &mut FrameApp) {
    let key = talks::tool_keys(&s.talk.transcript)
        .into_iter()
        .last()
        .unwrap_or_default();
    s.talk
        .transcript
        .apply(&TranscriptIntent::ToggleRow(RowRef(key)));
}

// Why: the server's confirmation, which takes the request off the list.
fn resolve(s: &mut FrameApp) {
    let call = talks::approval_call(&s.talk.transcript);
    s.talk.transcript.confirm(&call);
}

fn ask_again(s: &mut FrameApp) {
    s.talk.transcript = talks::approval();
}

fn send(s: &mut FrameApp) {
    apply_c(s, ComposerIntent::Send);
}

fn back_home(s: &mut FrameApp) {
    apply(s, FrameIntent::NewSession);
    s.talk.composer.draft = TextEdit::new(DRAFT);
}

const fn flow(
    id: &'static str,
    purpose: &'static str,
    seed: fn() -> FrameApp,
    acts: &'static [Act<FrameApp>],
    transitions: &'static [Reversible<FrameApp>],
) -> Flow<FrameApp> {
    Flow {
        id,
        purpose,
        seed,
        view,
        viewport: DESKTOP,
        acts,
        transitions,
    }
}

pub static STREAM_REVEAL: Flow<FrameApp> = flow(
    "talk-stream-reveal",
    "A streamed reply's rows arrive at the end of the transcript, which follows them",
    streaming,
    &[Act::Intent(reveal)],
    &[Reversible {
        name: "stream-reveal",
        forward: reveal,
        back: unreveal,
    }],
);

pub static TOOL_EXPAND: Flow<FrameApp> = flow(
    "talk-tool-expand",
    "A tool row opens in place and closes again",
    ready,
    &[Act::Intent(toggle_tool), Act::Intent(toggle_tool)],
    &[Reversible {
        name: "tool-expand",
        forward: toggle_tool,
        back: toggle_tool,
    }],
);

pub static APPROVAL_RESOLVE: Flow<FrameApp> = flow(
    "talk-approval-resolve",
    "A confirmed approval leaves the transcript and the call runs on",
    approval,
    &[Act::Intent(resolve)],
    &[Reversible {
        name: "approval-resolve",
        forward: resolve,
        back: ask_again,
    }],
);

pub static FIRST_SEND: Flow<FrameApp> = flow(
    "talk-first-send",
    "The first send from the empty session carries the composer to the dock in one flight",
    drafted,
    &[Act::Intent(send)],
    &[Reversible {
        name: "first-send",
        forward: send,
        back: back_home,
    }],
);
