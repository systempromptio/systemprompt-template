//! The Drive page's presses and effects:
//!
//! a folder or a crumb opened, a document pushed on the working pane and
//! closed, the order, search, Load more and Retry applied to the live state,
//! and each effect carried out on the Drive extension's handle.

use chrono::Utc;
use systemprompt_drive::view::DocumentItem;
use systemprompt_harness::client::screen::destinations::DestinationAdmission;
use systemprompt_harness::client::screen::drive::{FolderNode, local_path};
use systemprompt_identifiers::{DocumentFolderId, DocumentId};
use systemprompt_ui_views::drive::DriveIntent;
use systemprompt_ui_views::frame::work::{WorkIntent, WorkSubject};
use systemprompt_ui_views::transcript::RowRef;

use super::super::work::review::ProposalVerdict;
use super::super::{Effect, LiveApp, members, work};
use super::drive::{DriveEffect, admission, admitted, is_open, key_of, sort_of};
use super::drive_folder::{choose_folder, stop_sync};
use super::drive_levels::{read_level, read_open_levels};
use super::drive_model::{Picked, build, picked};
use super::drive_threads::{cancel_reply, reply_to, resolve_thread, send_reply};
use super::governance_intents::follow_admission;

impl LiveApp {
    pub(in super::super) fn rebuild_drive(&mut self) {
        self.drive.changed();
        self.drive.page = build(&self.drive, admission(self), Utc::now());
    }

    // Why: an open Drive or Governance page follows what the instance
    // admits: admitted again it reads afresh, withdrawn it says why at once.
    pub(in super::super) fn follow_admissions(&mut self) {
        let was = self.drive.page.admission;
        if is_open(self) && admitted(self) && was != DestinationAdmission::Admitted {
            read(self);
        } else {
            self.rebuild_drive();
        }
        follow_admission(self);
    }
}

fn reload(app: &mut LiveApp) {
    app.drive.problem = None;
    let generation = app.drive.browse.begin(false);
    let query = app.drive.browse.list_query(None);
    app.push(Effect::Drive(DriveEffect::Documents { generation, query }));
}

// Why: the list shows what is held and reads the folders and the list
// again; where it is drawn is the working pane's.
pub fn read(app: &mut LiveApp) {
    if !admitted(app) {
        return;
    }
    app.push(Effect::Drive(DriveEffect::Folders));
    read_open_levels(app);
    reload(app);
    crate::live::drive::ui::follow(app);
    app.rebuild_drive();
}

fn folder_in(nodes: &[FolderNode], id: &str) -> Option<DocumentFolderId> {
    nodes.iter().find_map(|n| {
        if n.id == id {
            Some(n.id.clone())
        } else {
            folder_in(&n.children, id)
        }
    })
}

fn folder_id(app: &LiveApp, id: &str) -> Option<DocumentFolderId> {
    folder_in(app.drive.browse.folders.ready()?, id)
}

fn document(app: &LiveApp, id: &str) -> Option<DocumentItem> {
    let listed = app
        .drive
        .browse
        .documents
        .ready()
        .unwrap_or(&app.drive.held);
    listed.iter().find(|item| item.id == id).cloned()
}

fn enter(app: &mut LiveApp, row: &RowRef) {
    let Some(target) = picked(row) else {
        return;
    };
    match target {
        Picked::Root => {
            app.drive.browse.folder = None;
            reload(app);
        },
        Picked::Folder(id) => {
            let Some(id) = folder_id(app, id) else {
                return;
            };
            app.drive.browse.expanded.insert(id.clone());
            read_level(app, &id);
            app.drive.browse.folder = Some(id);
            reload(app);
        },
        Picked::Document(id) => {
            if let Some(item) = document(app, id) {
                let subject = WorkSubject::Document {
                    id: item.id.to_string(),
                    title: item.name,
                };
                work::work(app, WorkIntent::Open(subject));
            }
        },
    }
}

// Why: a folder shut while it is the open one closes back to the scope's
// list; one opened becomes the open folder.
fn toggle(app: &mut LiveApp, row: &RowRef) {
    let Some(Picked::Folder(id)) = picked(row) else {
        return;
    };
    let Some(id) = folder_id(app, id) else {
        return;
    };
    app.drive.browse.toggle_folder(&id);
    if app.drive.browse.expanded.contains(&id) {
        read_level(app, &id);
        app.drive.browse.folder = Some(id);
        reload(app);
    } else if app.drive.browse.folder.as_ref() == Some(&id) {
        app.drive.browse.folder = None;
        reload(app);
    }
}

fn more(app: &mut LiveApp) {
    let Some(cursor) = app.drive.browse.next_cursor.clone() else {
        return;
    };
    let generation = app.drive.browse.begin(true);
    let query = app.drive.browse.list_query(Some(cursor));
    app.push(Effect::Drive(DriveEffect::Documents { generation, query }));
}

fn retry(app: &mut LiveApp) {
    app.push(Effect::Drive(DriveEffect::Folders));
    read_open_levels(app);
    reload(app);
    if let Some(open) = app.drive.open.as_mut() {
        open.read = None;
        let id = open.id.clone();
        app.push(Effect::Drive(DriveEffect::Preview(id)));
    }
}

// Why: a conflict is settled where both copies lie: the sync folder that
// holds the copy kept beside the original.
fn resolve(app: &mut LiveApp, row: &RowRef) {
    let folder = app
        .drive
        .sync
        .root
        .as_deref()
        .and_then(|root| local_path(root, &row.0))
        .and_then(|file| file.parent().map(std::path::Path::to_path_buf));
    if let Some(folder) = folder {
        app.push(Effect::Drive(DriveEffect::Reveal(folder)));
    }
}

pub fn intent(app: &mut LiveApp, intent: DriveIntent) {
    tracing::debug!(surface = "drive", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    match intent {
        DriveIntent::Open(row) | DriveIntent::OpenCrumb(row) => enter(app, &row),
        DriveIntent::ToggleFolder(row) => toggle(app, &row),
        DriveIntent::ClosePreview => {
            app.drive.open = None;
            app.drive.browse.selected = None;
            work::leave_detail(app, |s| matches!(s, WorkSubject::Document { .. }));
            work::centre::settle_side(app);
        },
        DriveIntent::CycleSort => {
            let next = sort_of(app.drive.browse.sort).next();
            app.drive.browse.set_sort(key_of(next));
        },
        DriveIntent::Search => {
            app.drive.browse.query = app.drive.search.text.clone();
            reload(app);
        },
        DriveIntent::ClearSearch => {
            app.drive.search.clear();
            app.drive.browse.query.clear();
            reload(app);
        },
        DriveIntent::LoadMore => more(app),
        DriveIntent::RetryLoad => retry(app),
        DriveIntent::RetrySync => app.push(Effect::Drive(DriveEffect::SyncNow)),
        DriveIntent::ToggleSyncIssues => app.drive.issues_open = !app.drive.issues_open,
        DriveIntent::Resolve(row) => resolve(app, &row),
        DriveIntent::OpenInBrowser(row) => {
            let id = match picked(&row) {
                Some(Picked::Document(id)) => document(app, id).map(|item| item.id),
                Some(Picked::Root | Picked::Folder(_)) | None => None,
            };
            app.push(Effect::Drive(DriveEffect::OpenInBrowser(id)));
        },
        // Why: a proposed edit is accepted by a person's own browser session,
        // never the app's agent-classed sign-in, so its review opens the
        // document's page on the instance, which lists its proposals.
        DriveIntent::ReviewInBrowser(row) => {
            if let Ok(id) = DocumentId::try_new(row.0) {
                app.push(Effect::Drive(DriveEffect::OpenInBrowser(Some(id))));
            }
        },
        DriveIntent::AcceptProposal(row) => {
            work::review::decide(app, &row, ProposalVerdict::Accept)
        },
        DriveIntent::RejectProposal(row) => {
            work::review::decide(app, &row, ProposalVerdict::Reject)
        },
        // Why: the instance offers no access request route, so the page
        // draws no Ask for access and no key reaches it (N13).
        DriveIntent::AskForAccess => {},
        DriveIntent::ChooseSyncFolder => choose_folder(app),
        DriveIntent::StopSync => stop_sync(app),
        DriveIntent::ReplyTo(row) => reply_to(app, &row),
        DriveIntent::CancelReply => cancel_reply(app),
        DriveIntent::SendReply => send_reply(app),
        DriveIntent::ResolveThread(row) => resolve_thread(app, &row),
        DriveIntent::OpenReference(reference) => {
            members::messages::open_reference(app, reference);
        },
    }
    app.rebuild_drive();
}
