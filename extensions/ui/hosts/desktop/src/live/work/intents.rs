//! The working pane's presses: each answered on the state at once, with what
//! needs the services queued as an effect, as `live::intents` answers the
//! frame's.
//!
//! A move of the pane ends in [`super::follow`], which sends the binding and
//! the watch that follow.

use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::frame::work::{DestinationView, Side, WorkIntent, WorkSubject};
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::drive::{DriveEffect, OpenDocument};
use super::super::destinations::{brain, drive, governance, notifications};
use super::super::{Effect, LiveApp};
use super::state::{ProposalsLoad, pane_width, sidebar_width};
use super::{WorkEffect, follow};

fn save(app: &mut LiveApp) {
    app.push(Effect::SavePrefs(app.prefs()));
}

fn set_pane(app: &mut LiveApp, open: bool) {
    app.work.side.open = open;
    if open {
        app.work.last_opened = Side::Pane;
    }
    save(app);
}

// Why: a destination's list is drawn in the pane and the centre stays the
// conversation, so showing it only starts its reads.
fn read_destination(app: &mut LiveApp, view: DestinationView) {
    match view {
        DestinationView::Inbox => notifications::read(app),
        DestinationView::Drive => drive::read(app),
        DestinationView::Brain => brain::read(app),
        DestinationView::Governance => governance::read(app),
    }
}

fn open_document(app: &mut LiveApp, id: &str, title: &str) {
    let Ok(id) = DocumentId::try_new(id.to_owned()) else {
        return;
    };
    if app.drive.open.as_ref().is_none_or(|open| open.id != id) {
        app.drive.browse.selected = Some(id.clone());
        app.drive.open = Some(OpenDocument {
            id: id.clone(),
            name: title.to_owned(),
            read: None,
        });
        app.push(Effect::Drive(DriveEffect::Preview(id)));
        app.rebuild_drive();
    }
}

pub(super) fn load_proposals(app: &mut LiveApp, document: &str) {
    let held = app.work.proposals.entry(document.to_owned()).or_default();
    held.load = ProposalsLoad::Loading;
    app.push(Effect::Work(WorkEffect::LoadProposals(document.to_owned())));
}

// Why: what showing a subject needs read: a document's preview and
// proposals, a change's diff, a fact or notice opened in its destination's
// state, a destination's list.
fn arrive(app: &mut LiveApp) {
    let Some(subject) = app.work.pane.current().cloned() else {
        return;
    };
    match subject {
        WorkSubject::Document { id, title } => {
            open_document(app, &id, &title);
            load_proposals(app, &id);
        },
        WorkSubject::Change { path, .. } => app.open_change(&path),
        WorkSubject::Fact { id, .. } => brain::show_fact(app, &RowRef(id)),
        WorkSubject::Notice { id, .. } => notifications::show(app, &RowRef(id)),
        WorkSubject::Destination(view) => read_destination(app, view),
        WorkSubject::Decision { .. } => governance::show_decision(app),
        WorkSubject::Artifact { .. } | WorkSubject::SessionDetails { .. } => {},
    }
}

pub(super) fn open(app: &mut LiveApp, subject: WorkSubject) {
    app.work.pane.open(subject);
    app.work.cleared = false;
    if !app.work.side.open {
        set_pane(app, true);
    }
    arrive(app);
}

// Why: an empty pane opened on a session shows what the details panel
// showed, so the toggle that replaced it still opens on something.
fn toggle_pane(app: &mut LiveApp) {
    let open = !app.work.side.open;
    if open
        && app.work.pane.is_empty()
        && let Some(session) = app.current().cloned()
    {
        app.work.pane.open(WorkSubject::SessionDetails { session });
    }
    set_pane(app, open);
}

pub fn work(app: &mut LiveApp, intent: WorkIntent) {
    tracing::debug!(surface = "work", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    match intent {
        WorkIntent::TogglePane => toggle_pane(app),
        WorkIntent::ToggleSidebar => {
            let open = !app.work.sidebar.open;
            app.work.sidebar.open = open;
            if open {
                app.work.last_opened = Side::Sidebar;
            }
            app.set_sidebar(open);
            save(app);
        },
        WorkIntent::ResizeSidebar(width) => {
            let width = sidebar_width(width);
            app.work.sidebar.width = width;
            app.window.sidebar.width = width;
            save(app);
        },
        WorkIntent::ResizePane(width) => {
            app.work.side.width = pane_width(width);
            save(app);
        },
        WorkIntent::Open(subject) => open(app, subject),
        WorkIntent::Back => {
            app.work.pane.back();
            app.work.cleared = false;
            arrive(app);
        },
        WorkIntent::Forward => {
            app.work.pane.forward();
            app.work.cleared = false;
            arrive(app);
        },
        WorkIntent::Close => {
            app.work.pane.close();
            app.work.cleared = false;
            set_pane(app, false);
        },
        WorkIntent::ClearBinding => app.work.cleared = true,
        WorkIntent::AskAbout => {
            app.work.cleared = false;
            app.push(Effect::FocusInput);
        },
        WorkIntent::ReloadProposals { document } => {
            if let Some(held) = app.work.proposals.get_mut(&document) {
                held.queue.clear();
            }
            load_proposals(app, &document);
        },
    }
    follow(app);
}
