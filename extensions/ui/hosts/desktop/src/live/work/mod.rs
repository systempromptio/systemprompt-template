//! The working pane in the live window: the right-hand column that holds the
//! subject in hand beside the conversation, and the binding of the open
//! session to it. [`state`] is what the window holds (the pane's history,
//! both sides' widths, the open document's proposals, the session's
//! artifacts and the form drafts), [`intents`] answers the pane's and the
//! artifact's presses, [`effects`] carries out what needs the services,
//! [`reduce`] takes in their answers and the store's changes, [`convert`]
//! turns core's records into the views' models and [`view`] draws the
//! pane's body and the composer's subject chip.
//!
//! The binding the engine holds for the open session always equals the
//! pane's bound subject: [`follow`] compares the two after every change and
//! sends only the difference, so a press, an arrival and a switch of session
//! all go through the same rule.
//!
//! Inbox, Drive, Brain and Governance open here, never in the centre: a
//! destination's list is a [`WorkSubject::Destination`], and a row opened
//! from it pushes its detail on the pane's history.

pub mod convert;
pub mod details;
pub mod effects;
pub mod forms;
pub mod intents;
pub mod reduce;
pub mod state;
pub mod strings;
pub mod view;

use systemprompt_ui_views::frame::work::{DestinationView, WorkIntent, WorkSubject};

pub use effects::{WorkEffect, WorkEvent};
pub use forms::artifact;
pub use intents::work;
pub use reduce::{on_change, work_event};
pub use state::{Bound, WorkRestore, WorkState};

use super::destinations::{brain, drive, governance, notifications};
use super::{Effect, LiveApp};

// Why: the document the pane shows is the one whose live channel is
// followed, whether or not the conversation is bound to it.
fn shown_document(app: &LiveApp) -> Option<String> {
    match app.work.pane.current() {
        Some(WorkSubject::Document { id, .. }) => Some(id.clone()),
        _ => None,
    }
}

fn follow_binding(app: &mut LiveApp) {
    let context = if app.work.cleared {
        None
    } else {
        app.work
            .pane
            .bound()
            .and_then(|subject| convert::context(subject, app))
    };
    let want = app
        .current()
        .cloned()
        .map(|session| Bound { session, context });
    let old = app.work.sent.clone();
    if old == want {
        return;
    }
    if let Some(old) = &old
        && old.context.is_some()
        && want.as_ref().is_none_or(|w| w.session != old.session)
    {
        app.push(Effect::Work(WorkEffect::BindWork {
            session: old.session.clone(),
            context: None,
        }));
    }
    if let Some(want) = &want {
        let had = old
            .as_ref()
            .is_some_and(|o| o.session == want.session && o.context.is_some());
        if want.context.is_some() || had {
            app.push(Effect::Work(WorkEffect::BindWork {
                session: want.session.clone(),
                context: want.context.clone(),
            }));
        }
    }
    app.work.sent = want;
}

fn follow_watch(app: &mut LiveApp) {
    let want = shown_document(app);
    if app.work.watching == want {
        return;
    }
    match &want {
        Some(id) => app.push(Effect::Work(WorkEffect::WatchDocument(id.clone()))),
        None => app.push(Effect::Work(WorkEffect::Unwatch)),
    }
    app.work.watching = want;
}

// Why: a session's artifacts are read once when it becomes the open one;
// another session's are dropped with their drafts.
fn follow_artifacts(app: &mut LiveApp) {
    let current = app.current().cloned();
    if app.work.artifacts_for == current {
        return;
    }
    app.work.artifacts.clear();
    app.work.drafts.clear();
    app.work.artifacts_for.clone_from(&current);
    if let Some(session) = current {
        app.push(Effect::Work(WorkEffect::LoadArtifacts(session)));
    }
}

// Why: run after every press and arrival that can move the pane or the
// open session, and from `take_effects`, so a switch of session made
// anywhere re-binds the pane's subject to the new session.
pub fn follow(app: &mut LiveApp) {
    follow_artifacts(app);
    follow_binding(app);
    follow_watch(app);
}

// Why: the destination a subject belongs to, so a list and the details
// pushed from it read as the one place the sidebar marks.
#[must_use]
pub const fn destination_of(subject: &WorkSubject) -> Option<DestinationView> {
    match subject {
        WorkSubject::Destination(view) => Some(*view),
        WorkSubject::Document { .. } => Some(DestinationView::Drive),
        WorkSubject::Fact { .. } => Some(DestinationView::Brain),
        WorkSubject::Decision { .. } => Some(DestinationView::Governance),
        WorkSubject::Notice { .. } => Some(DestinationView::Inbox),
        WorkSubject::Artifact { .. }
        | WorkSubject::Change { .. }
        | WorkSubject::SessionDetails { .. } => None,
    }
}

// Why: the destination the open pane shows, its list or a detail of it.
#[must_use]
pub fn shown_destination(app: &LiveApp) -> Option<DestinationView> {
    if !app.work.side.open {
        return None;
    }
    app.work.pane.current().and_then(destination_of)
}

#[must_use]
pub fn shows(app: &LiveApp, view: DestinationView) -> bool {
    shown_destination(app) == Some(view)
}

// Why: the destination a frame id names (a sidebar row, a chord, a palette
// entry); Settings and the ids no destination answers to name none.
#[must_use]
pub fn view_of(id: &str) -> Option<DestinationView> {
    match id {
        notifications::ID => Some(DestinationView::Inbox),
        drive::ID => Some(DestinationView::Drive),
        brain::ID => Some(DestinationView::Brain),
        governance::ID => Some(DestinationView::Governance),
        _ => None,
    }
}

#[must_use]
pub const fn id_of(view: DestinationView) -> &'static str {
    match view {
        DestinationView::Inbox => notifications::ID,
        DestinationView::Drive => drive::ID,
        DestinationView::Brain => brain::ID,
        DestinationView::Governance => governance::ID,
    }
}

// Why: a destination the instance does not admit takes no press, so its
// chord and its palette entry open nothing.
pub fn open_destination(app: &mut LiveApp, view: DestinationView) {
    let admitted = match view {
        DestinationView::Inbox => notifications::admitted(app),
        DestinationView::Drive => drive::admitted(app),
        DestinationView::Brain => brain::admitted(app),
        DestinationView::Governance => governance::admitted(app),
    };
    if admitted {
        work(app, WorkIntent::Open(WorkSubject::Destination(view)));
    }
}

// Why: Escape in the pane and a detail's own way back go back through the
// pane's history, and close the pane from its first subject.
pub fn leave(app: &mut LiveApp) {
    let intent = if app.work.pane.can_back() {
        WorkIntent::Back
    } else {
        WorkIntent::Close
    };
    work(app, intent);
}

// Why: a detail's own close (a fact's, a preview's, a notice's, a diff's)
// leaves the pane only while that detail is the subject shown.
pub fn leave_detail(app: &mut LiveApp, shown: fn(&WorkSubject) -> bool) {
    if app.work.pane.current().is_some_and(shown) {
        leave(app);
    }
}
