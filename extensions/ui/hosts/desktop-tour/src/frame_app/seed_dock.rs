//! Seeds for what holds the composer's place: an approval at each of its
//! stages, the queue of three, a question, the notices and the review of a
//! reverted session, each in the docks the live host draws.

use systemprompt_harness::client::screen::session_header::HeaderState;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::docks::{DockIntent, DockNotice, PendingReview, SendFailure};

use super::seed::session_id;
use super::seed_talk::{busy, offline, open, press, ready};
use super::{FrameApp, talks};

pub const REASON: &str = "Use .env.example instead";
const INSTANCE: &str = "Acme production";
const UNSENT: &str = "The instance did not answer";
const DRAFT: &str = "Add a test for an expired token.";

// Why: Always allow is a stage: the rule it would add, waiting for Confirm.
pub fn widening() -> FrameApp {
    press(busy(open(&talks::approval_widenable())), DockIntent::Widen)
}

pub fn reason() -> FrameApp {
    let mut app = press(super::seed_talk::approval(), DockIntent::OpenReason);
    if let Some(call) = app.talk.dock.head().map(|h| h.id().to_owned()) {
        *app.talk.dock.text_mut(&call) = TextEdit::new(REASON);
    }
    app
}

pub fn queue() -> FrameApp {
    busy(open(&talks::queue()))
}

pub fn expanded() -> FrameApp {
    let mut app = super::seed_talk::approval();
    app.talk.dock.apply(&DockIntent::ToggleExpand);
    app
}

pub fn question() -> FrameApp {
    busy(open(&talks::question()))
}

pub fn sign_in() -> FrameApp {
    let mut app = ready();
    app.talk.dock.set_notice(DockNotice::SignInExpired {
        instance: Some(INSTANCE.to_owned()),
    });
    app
}

// Why: lowered, the notice is one line over the composer, so the person
// keeps writing while the connection is out.
pub fn offline_lowered() -> FrameApp {
    let mut app = offline();
    app.talk.dock.apply(&DockIntent::Collapse);
    app
}

// Why: the draft stays in the composer's state, so Edit draft finds it.
pub fn send_failed_notice() -> FrameApp {
    let mut app = ready();
    app.talk.composer.draft = TextEdit::new(DRAFT);
    app.talk
        .dock
        .set_notice(DockNotice::SendFailed(SendFailure::new(UNSENT)));
    app
}

// Why: the engine makes a revert final on the next prompt, so the review
// holds the composer's place until the person restores or writes on.
pub fn review() -> FrameApp {
    let mut app = ready();
    if let HeaderState::Ready(h) = &mut app.header {
        h.reverted = true;
    }
    let session = session_id(1);
    app.talk
        .dock
        .set_review(PendingReview::new(session.as_ref(), None));
    app
}
