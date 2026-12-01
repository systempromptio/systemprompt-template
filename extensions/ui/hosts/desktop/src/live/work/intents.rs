//! The working pane's presses: each answered on the state
//! at once, with what needs the services queued as an effect, as
//! `live::intents` answers the frame's. A move of the pane ends in
//! [`super::follow`], which sends the binding and the watch that follow.

use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::brain::BrainIntent;
use systemprompt_ui_views::drive::ProposalState;
use systemprompt_ui_views::frame::work::{DestinationView, Side, WorkIntent, WorkSubject};
use systemprompt_ui_views::notifications::NotificationIntent;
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

// Why: the reads a destination's own `open` starts, without the page it
// also turns to: the list is drawn in the pane, the centre stays the
// conversation.
fn read_destination(app: &mut LiveApp, view: DestinationView) {
    let page = app.page.clone();
    match view {
        DestinationView::Inbox => notifications::open(app),
        DestinationView::Drive => drive::open(app),
        DestinationView::Brain => brain::open(app),
        DestinationView::Governance => governance::open(app),
    }
    app.page = page;
}

fn open_document(app: &mut LiveApp, id: &str, title: &str) {
    let Ok(id) = DocumentId::try_new(id.to_owned()) else {
        return;
    };
    if app.drive.open.as_ref().is_none_or(|open| open.id != id) {
        app.drive.browse.selected = Some(id.clone());
        app.drive.open = Some(OpenDocument { id: id.clone(), name: title.to_owned(), read: None });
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
        WorkSubject::Fact { id, .. } => brain::intent(app, BrainIntent::OpenFact(RowRef(id))),
        WorkSubject::Notice { id, .. } => {
            notifications::intent(app, NotificationIntent::Open(RowRef(id)));
        },
        WorkSubject::Destination(view) => read_destination(app, view),
        WorkSubject::Decision { .. } | WorkSubject::Artifact { .. } | WorkSubject::SessionDetails { .. } => {},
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

fn shown_document(app: &LiveApp) -> Option<String> {
    match app.work.pane.current() {
        Some(WorkSubject::Document { id, .. }) => Some(id.clone()),
        _ => None,
    }
}

fn resolve(app: &mut LiveApp, document: &str, proposal: &str, accept: bool) {
    let Some(card) = app
        .work
        .proposals
        .get_mut(document)
        .and_then(|held| held.cards.iter_mut().find(|c| c.id == proposal))
    else {
        return;
    };
    if card.state.busy() || matches!(card.state, ProposalState::Conflict { .. }) {
        return;
    }
    card.state = if accept { ProposalState::Accepting } else { ProposalState::Rejecting };
    app.push(Effect::Work(WorkEffect::ResolveProposal {
        document: document.to_owned(),
        proposal: proposal.to_owned(),
        accept,
        note: None,
    }));
}

// Why: Accept all sends one decision at a time, oldest first, so a later
// proposal is judged against the document the earlier one left.
pub(super) fn accept_next(app: &mut LiveApp, document: &str) {
    let next = app.work.proposals.get_mut(document).and_then(|held| {
        if held.queue.is_empty() {
            None
        } else {
            Some(held.queue.remove(0))
        }
    });
    if let Some(proposal) = next {
        resolve(app, document, &proposal, true);
    }
}

fn accept_all(app: &mut LiveApp, document: &str) {
    let Some(held) = app.work.proposals.get_mut(document) else {
        return;
    };
    if held.cards.iter().any(|c| c.state.busy()) {
        return;
    }
    held.queue = held
        .cards
        .iter()
        .filter(|c| matches!(c.state, ProposalState::Open | ProposalState::Failed { .. }))
        .map(|c| c.id.clone())
        .collect();
    accept_next(app, document);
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
        WorkIntent::AcceptProposal(proposal) => {
            if let Some(document) = shown_document(app) {
                resolve(app, &document, &proposal, true);
            }
        },
        WorkIntent::RejectProposal(proposal) => {
            if let Some(document) = shown_document(app) {
                resolve(app, &document, &proposal, false);
            }
        },
        WorkIntent::AcceptAllProposals { document } => accept_all(app, &document),
        WorkIntent::ReloadProposals { document } => {
            if let Some(held) = app.work.proposals.get_mut(&document) {
                held.queue.clear();
            }
            load_proposals(app, &document);
        },
    }
    follow(app);
}
