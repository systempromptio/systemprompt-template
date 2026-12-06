//! The desktop as the Drive section's host: the window lends the section's
//! state, and each request is carried out through the Drive actions' client
//! calls, the uploads, the clipboard and the save dialog. Every answer the
//! actions hear is also taken into the section, so the section and the
//! window's own Drive state follow the same instance side by side.
//!
//! A read the section asks for carries the actions' generation, so an
//! answer to a superseded read is dropped here and never reaches it.

mod carry;
mod convert;
mod convert_reads;
mod document;
mod edits;
mod entries;
mod reader;
mod share;
mod uploads;

use std::path::PathBuf;

use systemprompt_identifiers::{DocumentFolderId, DocumentId};
use systemprompt_ui_sections::drive::model::Entry;
use systemprompt_ui_sections::drive::{
    DriveAnswer as Answer, DriveAsked, DrivePort, DriveProblem as Problem, DriveRequest as Request,
    DriveState as Section, Ticket, answer,
};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_sections::scheduled::InstanceFault;

use super::actions::{OpTicket, UploadTicket};
use crate::live::LiveApp;
use crate::live::destinations::drive::DriveProblem;
use crate::platform::file_drop::DropUpload;

pub(crate) use convert::heard;
pub(crate) use document::{anchors, open, presence, previewed};
pub(crate) use entries::named;
#[cfg(test)]
pub(crate) use uploads::on_files as files_dropped;
pub(crate) use uploads::{began as uploads_began, drop_zone};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Waited {
    NewFolder,
    NewDocument,
    Op(OpTicket),
    Folder(DocumentFolderId),
    Untrash(DocumentId),
    Copy(DocumentId),
    Comment(DocumentId),
    Reply(DocumentId),
    Settle(OpTicket),
    Restore(DocumentId),
    Share(DocumentId),
}

#[derive(Debug, Clone)]
struct Wait {
    on: Waited,
    ticket: Option<Ticket>,
}

#[derive(Debug, Clone)]
struct Reading {
    generation: u64,
    folder: Option<DocumentFolderId>,
    extends: bool,
    documents: Option<(Vec<Entry>, bool)>,
    folders: Option<Vec<Entry>>,
}

#[derive(Debug, Clone)]
struct Picking {
    parent: Option<DocumentFolderId>,
}

#[derive(Debug, Clone, Default)]
pub struct DriveSession {
    // Why: the window's Drive opens on Mine the first time it shows.
    begun: bool,
    reading: Option<Reading>,
    picking: Option<Picking>,
    waits: Vec<Wait>,
    uploads: Vec<(UploadTicket, Ticket)>,
    dropped: Option<DropUpload>,
    sharing: Option<share::ShareRead>,
    previewing: Option<DocumentId>,
    pub(crate) anchors: Vec<systemprompt_ui_screens::build::drive::AnchorChoice>,
}

impl DrivePort for LiveApp {
    fn drive(&mut self) -> &mut Section {
        &mut self.drive.section
    }

    fn request(&mut self, request: Request) {
        carry::carry(self, request);
    }
}

// Why: the Drive shown: the list read in the window's language, on Mine
// the first time, and wherever the person left it after that.
pub(crate) fn begin(app: &mut LiveApp) {
    if !std::mem::replace(&mut app.drive.session.begun, true) {
        app.drive.section.scope = systemprompt_ui_sections::drive::model::DriveScope::Mine;
    }
    let locale = app.locale;
    systemprompt_ui_sections::drive::enter(app, locale);
}

const fn session(app: &mut LiveApp) -> &mut DriveSession {
    &mut app.drive.session
}

fn wait(app: &mut LiveApp, on: Waited, ticket: Option<Ticket>) {
    session(app).waits.push(Wait { on, ticket });
}

fn waited(app: &mut LiveApp, on: &Waited) -> Option<Wait> {
    let waits = &mut session(app).waits;
    let at = waits.iter().position(|w| &w.on == on)?;
    Some(waits.remove(at))
}

fn refuse(app: &mut LiveApp, asked: DriveAsked, problem: Problem) {
    answer(app, Answer::Refused { asked, problem });
}

const fn gone() -> Problem {
    Problem::Instance(InstanceFault::Gone)
}

const fn forbidden() -> Problem {
    Problem::Instance(InstanceFault::Forbidden)
}

pub(crate) const fn problem(problem: DriveProblem) -> Problem {
    use systemprompt_ui_screens::build::drive::DriveFailure as F;
    match problem {
        DriveProblem::Withheld => Problem::Unreachable,
        DriveProblem::NoOpener | DriveProblem::Unsaved => {
            Problem::Instance(InstanceFault::Answer(None))
        },
        DriveProblem::MissingFile => Problem::MissingFile,
        DriveProblem::Status(status) => Problem::Instance(InstanceFault::Answer(Some(status))),
        DriveProblem::Failed(failure) => Problem::Instance(match failure {
            F::SignedOut => InstanceFault::SignIn,
            F::Unreachable => InstanceFault::Network,
            F::NotFound => InstanceFault::Gone,
            F::Forbidden => InstanceFault::Forbidden,
            F::PersonOnly | F::SuggestOnly => InstanceFault::Policy,
            F::Conflict => InstanceFault::Answer(Some(409)),
            F::Invalid => InstanceFault::Answer(Some(400)),
            F::Cancelled | F::Failed => InstanceFault::Answer(None),
        }),
    }
}

fn row(id: &impl ToString) -> RowRef {
    RowRef(id.to_string())
}

fn document_id(at: &RowRef) -> Option<DocumentId> {
    DocumentId::try_new(at.0.clone()).ok()
}

fn folder_id(at: &RowRef) -> Option<DocumentFolderId> {
    DocumentFolderId::try_new(at.0.clone()).ok()
}

fn name_of(path: &std::path::Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

fn names(paths: &[PathBuf]) -> Vec<String> {
    paths.iter().map(|path| name_of(path)).collect()
}
