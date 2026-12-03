//! The desktop as the Drive section's host: the window lends the section's
//! state, and each request is carried out through the Drive actions' client
//! calls, the uploads, the clipboard and the save dialog. Every answer the
//! actions hear is also taken into the section, so the section and the
//! window's own Drive state follow the same instance side by side.
//!
//! A read the section asks for is numbered apart from the window's own, so
//! an answer to a superseded read is dropped here and never reaches it.

mod carry;
mod convert;
mod edits;
mod entries;
mod reader;
mod share;
mod uploads;

use std::path::PathBuf;

use systemprompt_identifiers::{DocumentFolderId, DocumentId};
use systemprompt_models::documents::client::DriveScope as ModelScope;
use systemprompt_ui_sections::drive::model::Entry;
use systemprompt_ui_sections::drive::{
    Asked, DriveAnswer as Answer, DrivePort, DriveProblem as Problem, DriveRequest as Request,
    DriveState as Section, Ticket, answer,
};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_sections::scheduled::InstanceFault;

use super::actions::{OpTicket, UploadTicket};
use crate::live::LiveApp;
use crate::live::destinations::drive::DriveProblem;
use crate::platform::file_drop::DropUpload;

pub(crate) use convert::heard;
pub(crate) use uploads::{began as uploads_began, drop_zone};

const SECTION_READS: u64 = 1 << 62;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Waited {
    NewFolder,
    NewDocument,
    Op(OpTicket),
    Folder(DocumentFolderId),
    Untrash(DocumentId),
    Copy(DocumentId),
    Comment(DocumentId),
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

#[derive(Debug, Clone, Default)]
pub struct DriveSession {
    reads: u64,
    reading: Option<Reading>,
    cursor: Option<String>,
    shown: Option<(ModelScope, Option<DocumentFolderId>)>,
    picking: Option<Option<DocumentFolderId>>,
    waits: Vec<Wait>,
    uploads: Vec<(UploadTicket, Ticket)>,
    dropped: Option<DropUpload>,
    sharing: Option<share::ShareRead>,
}

impl DrivePort for LiveApp {
    fn drive(&mut self) -> &mut Section {
        &mut self.drive.section
    }

    fn request(&mut self, request: Request) {
        carry::carry(self, request);
    }
}

fn session(app: &mut LiveApp) -> &mut DriveSession {
    &mut app.drive.session
}

fn wait(app: &mut LiveApp, on: Waited, ticket: Option<Ticket>) {
    session(app).waits.push(Wait { on, ticket });
}

fn waited(app: &mut LiveApp, on: &Waited) -> Option<Option<Ticket>> {
    let waits = &mut session(app).waits;
    let at = waits.iter().position(|w| &w.on == on)?;
    Some(waits.remove(at).ticket)
}

fn refuse(app: &mut LiveApp, asked: Asked, problem: Problem) {
    answer(app, Answer::Refused { asked, problem });
}

const fn gone() -> Problem {
    Problem::Instance(InstanceFault::Gone)
}

const fn forbidden() -> Problem {
    Problem::Instance(InstanceFault::Forbidden)
}

const fn problem(problem: DriveProblem) -> Problem {
    use systemprompt_harness::client::screen::drive::DriveFailure as F;
    match problem {
        DriveProblem::Withheld => Problem::Unreachable,
        DriveProblem::NoOpener | DriveProblem::Unsaved => {
            Problem::Instance(InstanceFault::Answer(None))
        },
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
    path.file_name()
        .map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned())
}

fn names(paths: &[PathBuf]) -> Vec<String> {
    paths.iter().map(|path| name_of(path)).collect()
}
