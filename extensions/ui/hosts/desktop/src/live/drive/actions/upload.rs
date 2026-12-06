//! Files brought into the Drive, each with its progress and its own cancel.
//!
//! They arrive dropped on a folder (`platform::file_drop`) or chosen in the
//! file or folder picker, and are sent one request each.

use std::path::{Path, PathBuf};

use systemprompt_device_members::drive::{DriveHandle, DriveWithheld};
use systemprompt_drive::client::ImportFile;
use systemprompt_drive::{DriveError, UploadProgress};
use systemprompt_identifiers::{ContextId, DocumentFolderId, DocumentId};
use systemprompt_models::documents::client::DriveCreated;
use systemprompt_traits::CancellationToken;
use systemprompt_ui_screens::build::drive::DriveFailure;

use super::upload_complete::Finish;
use crate::live::destinations::drive::DriveProblem;
use crate::platform::file_drop::DropUpload;

/// One upload, numbered in the order it was asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct UploadTicket(pub u64);

/// Why an upload did not land.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UploadFault {
    // Why: the file could not be read on this device.
    Unreadable,
    Cancelled,
    Problem(DriveProblem),
}

/// Where one upload stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UploadStage {
    Queued,
    Sending { sent: u64, total: u64 },
    Done(DocumentId),
    Failed(UploadFault),
}

/// One upload as the window shows it.
#[derive(Debug, Clone)]
pub struct DriveUploadItem {
    pub ticket: UploadTicket,
    pub path: PathBuf,
    pub name: String,
    pub folder: Option<DocumentFolderId>,
    pub stage: UploadStage,
    cancel: CancellationToken,
}

impl DriveUploadItem {
    #[must_use]
    pub const fn settled(&self) -> bool {
        matches!(self.stage, UploadStage::Done(_) | UploadStage::Failed(_))
    }
}

/// What the runner sends for one upload.
#[derive(Debug, Clone)]
pub struct DriveUploadJob {
    pub ticket: UploadTicket,
    pub path: PathBuf,
    pub name: String,
    pub folder: Option<DocumentFolderId>,
    pub context: Option<ContextId>,
    pub cancel: CancellationToken,
}

/// The uploads this window asked for, oldest first.
#[derive(Debug, Clone, Default)]
pub struct DriveUploads {
    next: u64,
    pub items: Vec<DriveUploadItem>,
}

fn name_of(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

impl DriveUploads {
    pub fn enqueue(
        &mut self,
        paths: &[PathBuf],
        folder: Option<&DocumentFolderId>,
        context: Option<&ContextId>,
    ) -> Vec<DriveUploadJob> {
        paths
            .iter()
            .map(|path| {
                self.next = self.next.wrapping_add(1);
                let item = DriveUploadItem {
                    ticket: UploadTicket(self.next),
                    path: path.clone(),
                    name: name_of(path),
                    folder: folder.cloned(),
                    stage: UploadStage::Queued,
                    cancel: CancellationToken::new(),
                };
                let job = DriveUploadJob {
                    ticket: item.ticket,
                    path: item.path.clone(),
                    name: item.name.clone(),
                    folder: item.folder.clone(),
                    context: context.cloned(),
                    cancel: item.cancel.clone(),
                };
                self.items.push(item);
                job
            })
            .collect()
    }

    // Why: a drop names its folder by the row it landed on.
    pub fn dropped(&mut self, upload: &DropUpload) -> Vec<DriveUploadJob> {
        // Why: discard-ok: the root zone has no folder id; a drop there goes to root.
        let folder = DocumentFolderId::try_new(upload.folder.id.clone()).ok();
        self.enqueue(&upload.paths, folder.as_ref(), None)
    }

    pub fn progress(&mut self, ticket: UploadTicket, progress: UploadProgress) {
        if let Some(item) = self.find(ticket).filter(|i| !i.settled()) {
            item.stage = UploadStage::Sending {
                sent: progress.sent_bytes,
                total: progress.total_bytes,
            };
        }
    }

    pub fn finished(&mut self, ticket: UploadTicket, result: Result<DocumentId, UploadFault>) {
        if let Some(item) = self.find(ticket) {
            item.stage = match result {
                Ok(id) => UploadStage::Done(id),
                Err(fault) => UploadStage::Failed(fault),
            };
        }
    }

    // Why: a cancel stops the request under way; the upload shows cancelled
    // at once rather than when the request ends.
    pub fn cancel(&mut self, ticket: UploadTicket) -> bool {
        let Some(item) = self.find(ticket).filter(|i| !i.settled()) else {
            return false;
        };
        item.cancel.cancel();
        item.stage = UploadStage::Failed(UploadFault::Cancelled);
        true
    }

    fn find(&mut self, ticket: UploadTicket) -> Option<&mut DriveUploadItem> {
        self.items.iter_mut().find(|i| i.ticket == ticket)
    }
}

fn fault(error: &DriveError) -> UploadFault {
    match error {
        DriveError::Cancelled => UploadFault::Cancelled,
        other => UploadFault::Problem(crate::live::destinations::drive::drive_problem(other)),
    }
}

pub async fn upload(
    handle: &DriveHandle,
    job: DriveUploadJob,
    progress: &(dyn Fn(UploadTicket, UploadProgress) + Send + Sync),
) -> Result<Box<DriveCreated>, UploadFault> {
    let drive = handle
        .client()
        .map_err(|DriveWithheld| UploadFault::Problem(DriveProblem::Withheld))?;
    let path = job.path.clone();
    let read = tokio::task::spawn_blocking(move || std::fs::read(path))
        .await
        .map_err(|error| {
            tracing::warn!(%error, "the file read for an upload did not finish");
            UploadFault::Unreadable
        })?;
    let bytes = read.map_err(|error| {
        tracing::warn!(%error, "a file to upload could not be read");
        UploadFault::Unreadable
    })?;
    let file = ImportFile {
        name: job.name,
        bytes: bytes.into(),
        mime: None,
        folder_id: job.folder,
        message: None,
        context_id: job.context,
    };
    let ticket = job.ticket;
    super::upload_complete::import(&drive, file, &|sent| progress(ticket, sent), &job.cancel)
        .await
        .map(Box::new)
        .map_err(|finish| match finish {
            Finish::Error(error) => fault(&error),
            Finish::Unsettled => UploadFault::Problem(DriveProblem::Failed(DriveFailure::Failed)),
        })
}
