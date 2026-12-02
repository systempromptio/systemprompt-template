//! The conversation's flows, over the desktop host's own state and view: a
//! streamed reply's rows appended, a tool row disclosed and a held call's
//! request answered.
//!
//! Each is reversed part of the way through.

use systemprompt_ui_desktop_tour::frame_app::session::apply_d;
use systemprompt_ui_desktop_tour::frame_app::{Conversation, FrameApp, seed_talk, talks, view};
use systemprompt_ui_views::docks::{DockIntent, DockRequest};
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

// Why: the request allowed and the server's confirmation: the docks let
// it go, so the call's waiting line leaves the transcript for its record.
fn resolve(s: &mut FrameApp) {
    if let Some(row) = s.talk.dock.head().map(DockRequest::row) {
        apply_d(s, DockIntent::Approve(row));
    }
    s.talk.confirm();
}

fn ask_again(s: &mut FrameApp) {
    s.talk = Conversation::open(&talks::approval());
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
    "A streamed reply's rows are appended at the end, the transcript pinned to them",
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
    "A tool row opens in place and closes again: a height change, no bounce",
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
    "A confirmed approval takes the waiting line off its call at once and the call runs on",
    approval,
    &[Act::Intent(resolve)],
    &[Reversible {
        name: "approval-resolve",
        forward: resolve,
        back: ask_again,
    }],
);
