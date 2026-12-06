//! The Drive's answers applied to the live state, and each effect carried
//! out on the Drive extension's handle: the applied instance's Drive client
//! for reads and links, and the local folder sync.

use chrono::Utc;
use systemprompt_device::client::{ClientError, TransportFailure};
use systemprompt_device_members::drive::{DriveHandle, DriveWithheld};
use systemprompt_drive::client::DriveClient;
use systemprompt_drive::error::DriveError;
use systemprompt_drive::view::DocumentItem;
use systemprompt_drive::{ListQuery, ReadView};
use systemprompt_harness::extension::ExtensionSettings;
use systemprompt_identifiers::DocumentFolderId;
use systemprompt_models::documents::client::DriveScope;
use systemprompt_ui_screens::build::drive::{
    DriveFailure, DriveLoad, PreviewText, comment_threads, web_link,
};

use super::super::{Event, LiveApp};
use super::drive::{DriveEffect, DriveEvent, DriveProblem, PreviewRead};
use super::drive_folder::save_folder;
use super::drive_levels::LevelRead;

const fn failure_of(problem: DriveProblem) -> DriveFailure {
    match problem {
        DriveProblem::Failed(failure) => failure,
        DriveProblem::Withheld
        | DriveProblem::NoOpener
        | DriveProblem::Unsaved
        | DriveProblem::MissingFile
        | DriveProblem::Status(_) => DriveFailure::Failed,
    }
}

impl LiveApp {
    pub(in super::super) fn on_drive(&mut self, event: DriveEvent) {
        match event {
            DriveEvent::Folders(Ok(folders)) => {
                self.drive.levels.folders.insert(None, folders);
                self.drive.refold();
            },
            DriveEvent::Level { folder, read } => self.on_level(folder, *read),
            DriveEvent::Folders(Err(problem)) => {
                self.drive.browse.folders = DriveLoad::Failed(failure_of(problem));
                self.drive.problem = Some(problem);
            },
            DriveEvent::Documents {
                generation,
                result: Ok(listing),
            } => {
                let items: Vec<DocumentItem> =
                    listing.documents.iter().map(DocumentItem::from).collect();
                if self
                    .drive
                    .browse
                    .apply_page(generation, items, listing.next_cursor)
                {
                    self.drive.held = self
                        .drive
                        .browse
                        .documents
                        .ready()
                        .cloned()
                        .unwrap_or_default();
                    self.drive.saved = Some(Utc::now());
                    self.drive.problem = None;
                    let names: Vec<(String, String)> = self
                        .drive
                        .held
                        .iter()
                        .map(|d| (d.id.to_string(), d.name.clone()))
                        .collect();
                    for (id, name) in names {
                        self.work.pane.retitle(&id, &name);
                    }
                }
            },
            DriveEvent::Documents {
                generation,
                result: Err(problem),
            } => {
                if self.drive.browse.fail_page(generation, failure_of(problem)) {
                    self.drive.problem = Some(problem);
                }
            },
            DriveEvent::Preview { id, read } => {
                crate::live::drive::port::previewed(self, &id, &read);
                if let Some(open) = self.drive.open.as_mut().filter(|o| o.id == id) {
                    open.read = Some(*read);
                }
            },
            DriveEvent::Sync(status) => {
                let before = std::mem::replace(&mut self.drive.sync, status);
                self.toast_conflicts(&before.conflicts);
            },
            // Why: an opened link needs nothing more from the window.
            DriveEvent::Opened(Ok(())) => {},
            DriveEvent::Opened(Err(problem)) => {
                tracing::warn!(?problem, "a Drive link could not be opened");
            },
            DriveEvent::FolderChosen(result) => self.on_folder_chosen(result),
            DriveEvent::FolderSet(result) => self.on_folder_set(result),
        }
        self.rebuild_drive();
        super::brain_knowledge::follow(self);
    }
}

fn client(handle: &DriveHandle) -> Result<DriveClient, DriveProblem> {
    handle
        .client()
        .map_err(|DriveWithheld| DriveProblem::Withheld)
}

// Why: core's failure keeps no status, so it is read here before the
// error is reduced; a 410 is the instance saying the document's file is
// gone from its storage.
const fn status_of(error: &DriveError) -> Option<u16> {
    match error {
        DriveError::NotFound { .. } => Some(404),
        DriveError::Forbidden { .. } | DriveError::AgentRefused { .. } => Some(403),
        DriveError::Conflict { .. } => Some(409),
        DriveError::Client(
            ClientError::Unauthorized { .. } | ClientError::SessionMismatch { .. },
        ) => Some(401),
        DriveError::Client(ClientError::RateLimited { .. }) => Some(429),
        DriveError::Client(ClientError::Protocol { status, .. }) => *status,
        DriveError::Client(ClientError::Unreachable {
            cause: TransportFailure::Status { status },
            ..
        }) => Some(*status),
        _ => None,
    }
}

pub(crate) fn problem(error: &DriveError) -> DriveProblem {
    let status = status_of(error);
    tracing::warn!(%error, ?status, detail = ?error, "a Drive call failed");
    match (status, DriveFailure::from(error)) {
        (Some(410), _) => DriveProblem::MissingFile,
        (Some(status), DriveFailure::Failed) => DriveProblem::Status(status),
        (_, failure) => DriveProblem::Failed(failure),
    }
}

async fn preview(client: &DriveClient, id: &systemprompt_identifiers::DocumentId) -> PreviewRead {
    let (detail, outline, revisions, comments) = tokio::join!(
        client.document(id),
        // Why: the text view names every paragraph, under the node a comment
        // on it carries; the outline view lists the headings alone, and under
        // other nodes, so a thread on a paragraph found no line to sit by.
        client.read(id, ReadView::Text),
        client.revisions(id),
        client.comments(id),
    );
    PreviewRead {
        detail: detail.map_err(|e| problem(&e)),
        text: outline
            .map(|o| PreviewText::from_outline(&o))
            .map_err(|e| problem(&e)),
        revisions: revisions.map_err(|e| problem(&e)),
        threads: comments.map(comment_threads).map_err(|e| problem(&e)),
    }
}

// Why: one page of a folder's documents is what a level shows; the open
// folder's own listing pages further.
const LEVEL_PAGE: u32 = 100;

async fn level(handle: &DriveHandle, folder: &DocumentFolderId) -> LevelRead {
    let drive = match client(handle) {
        Ok(drive) => drive,
        Err(withheld) => {
            return LevelRead {
                folders: Err(withheld),
                documents: Err(withheld),
            };
        },
    };
    let query = ListQuery {
        scope: DriveScope::Folder,
        folder: Some(folder.clone()),
        limit: Some(LEVEL_PAGE),
        ..ListQuery::default()
    };
    let (folders, listing) =
        tokio::join!(drive.folders(Some(folder)), drive.list_documents(&query));
    LevelRead {
        folders: folders.map_err(|e| problem(&e)),
        documents: listing
            .map(|l| l.documents.iter().map(DocumentItem::from).collect())
            .map_err(|e| problem(&e)),
    }
}

fn reveal(target: &str) -> Result<(), DriveProblem> {
    open::that_detached(target).map_err(|error| {
        tracing::warn!(%error, "the system could not open a Drive link");
        DriveProblem::NoOpener
    })
}

pub async fn run(handle: DriveHandle, settings: ExtensionSettings, effect: DriveEffect) -> Event {
    let heard = match effect {
        DriveEffect::Folders => DriveEvent::Folders(match client(&handle) {
            Ok(drive) => drive.folders(None).await.map_err(|e| problem(&e)),
            Err(withheld) => Err(withheld),
        }),
        DriveEffect::Level(folder) => {
            let read = level(&handle, &folder).await;
            DriveEvent::Level {
                folder,
                read: Box::new(read),
            }
        },
        DriveEffect::Documents { generation, query } => {
            let result = match client(&handle) {
                Ok(drive) => drive.list_documents(&query).await.map_err(|e| problem(&e)),
                Err(withheld) => Err(withheld),
            };
            DriveEvent::Documents { generation, result }
        },
        DriveEffect::Preview(id) => {
            let read = match client(&handle) {
                Ok(drive) => preview(&drive, &id).await,
                Err(withheld) => PreviewRead {
                    detail: Err(withheld),
                    text: Err(withheld),
                    revisions: Err(withheld),
                    threads: Err(withheld),
                },
            };
            DriveEvent::Preview {
                id,
                read: Box::new(read),
            }
        },
        DriveEffect::OpenInBrowser(id) => DriveEvent::Opened(
            client(&handle).and_then(|drive| reveal(&web_link(drive.base(), id.as_ref()))),
        ),
        DriveEffect::Reveal(folder) => DriveEvent::Opened(reveal(&folder.to_string_lossy())),
        DriveEffect::SyncNow => {
            handle.sync().sync_now();
            DriveEvent::Sync(handle.sync().status())
        },
        DriveEffect::SetFolder(folder) => DriveEvent::FolderSet(save_folder(&settings, folder)),
    };
    Event::Drive(heard)
}

#[cfg(test)]
#[path = "drive_run_tests.rs"]
mod tests;
