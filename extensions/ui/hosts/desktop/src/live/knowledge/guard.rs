//! The guard over an unsaved edit: leaving the open document while it holds
//! changes not saved asks first, through the document's own discard
//! question; Discard goes on to where the person was going, Keep editing
//! stays.

use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::knowledge::document::DocumentSave;

use super::super::{LiveApp, intents, palette};
use super::document;

/// Where the person was going when the guard asked.
#[derive(Debug, Clone, PartialEq)]
pub enum Leave {
    Document(String),
    Console,
    Frame(FrameIntent),
    Palette(String),
}

fn dirty(app: &mut LiveApp) -> bool {
    let doc = &mut app.knowledge.doc;
    doc.drain();
    doc.source.is_dirty() || doc.save == DocumentSave::Dirty
}

// Why: true when nothing is unsaved and the caller goes ahead; otherwise the
// question shows and the way out waits on it.
pub(super) fn clear_to_leave(app: &mut LiveApp, leave: Leave) -> bool {
    if !dirty(app) {
        return true;
    }
    app.knowledge.doc.confirm_discard = true;
    app.knowledge.leaving = Some(leave);
    false
}

// Why: the frame's presses that move the window to another page: the
// sidebar's destinations, home, a session or tab, settings, back and forward;
// the palette runs its commands through the same presses.
fn moves_page(intent: &FrameIntent) -> bool {
    match intent {
        FrameIntent::OpenDestination(id) => id != super::ID,
        FrameIntent::NewSession
        | FrameIntent::SelectSession(_)
        | FrameIntent::OpenHome
        | FrameIntent::OpenInstance
        | FrameIntent::GoBack
        | FrameIntent::GoForward
        | FrameIntent::PrevSession
        | FrameIntent::NextSession
        | FrameIntent::PrevUnseen
        | FrameIntent::NextUnseen
        | FrameIntent::NextOpenSession
        | FrameIntent::PrevOpenSession
        | FrameIntent::ReopenClosedSession => true,
        _ => false,
    }
}

// Why: the window leaving Knowledge for another page asks the same question;
// the frame and the palette call this before they act and act only on true,
// and Discard replays what was pressed.
pub fn may_leave(app: &mut LiveApp, to: Leave) -> bool {
    let moves = match &to {
        Leave::Frame(intent) => moves_page(intent),
        Leave::Document(_) | Leave::Console | Leave::Palette(_) => true,
    };
    !super::is_open(app) || !moves || clear_to_leave(app, to)
}

pub(super) fn go(app: &mut LiveApp, leave: Leave) {
    match leave {
        Leave::Document(id) => {
            app.knowledge.focus = Some(systemprompt_ui_views::transcript::RowRef(id.clone()));
            document::open(app, &id, None);
        },
        Leave::Console => super::console::show(app),
        Leave::Frame(intent) => intents::frame(app, intent),
        Leave::Palette(id) => palette::run(app, &id),
    }
}

pub(super) fn discarded(app: &mut LiveApp) {
    if let Some(leave) = app.knowledge.leaving.take() {
        go(app, leave);
    }
}

pub(super) fn kept(app: &mut LiveApp) {
    app.knowledge.doc.confirm_discard = false;
    app.knowledge.leaving = None;
}
