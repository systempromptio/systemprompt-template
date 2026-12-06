//! What the Drive's views ask of the system beside the client calls: the
//! watch's timer and the files chosen to upload.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use rune::FileDialogError;
use systemprompt_drive::client::ContentFormat;
use systemprompt_identifiers::{DocumentFolderId, DocumentId, DocumentRevisionId};
use systemprompt_ui_sections::drive::{DriveAnswer, DriveAsked, DriveProblem, answer};
use systemprompt_ui_sections::scheduled::InstanceFault;
use systemprompt_ui_views::components::theme::rune::{FileDialogOptions, Tx};

use super::super::super::runner::{ServiceLink, link, settle};
use super::super::super::{Effect, Event, LiveApp, platform_requests};
use super::super::sheet::pasted;
use super::{desks, watch};
use crate::platform::pdf::pages::{PdfJob, PdfSource};
use crate::platform::pdf::raster::PdfFault;
use crate::platform::pdf::worker::{PdfWorker, PdfiumRaster};
use crate::platform::save_dialog::SaveRequest;

/// What the Drive's views ask of the system.
#[derive(Debug, Clone)]
pub enum DriveUiEffect {
    // Why: `round` is the wait it answers, so a superseded wait drops.
    Watch {
        round: u64,
        after: Duration,
    },
    ChooseFiles,
    // Why: the open workbook's copy and paste through the clipboard.
    Copy(String),
    Paste,
    PdfFetch {
        document: DocumentId,
        revision: Option<DocumentRevisionId>,
        source: PdfSource,
    },
    PdfJobs(Vec<PdfJob>),
    // Why: the open live page's permissions, consent and tool calls.
    Live(super::live_frame::LiveCall),
    Download {
        document: DocumentId,
        name: String,
    },
    Export {
        document: DocumentId,
        name: String,
        format: ContentFormat,
    },
    // Why: one thumbnail ask for a card, and the wake for the next retry.
    Thumb {
        key: crate::platform::thumbs::ThumbKey,
        document: DocumentId,
    },
    ThumbWait {
        after: Duration,
    },
}

/// What the system answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DriveUiEvent {
    WatchDue(u64),
    // Why: the files, none when the person closed the dialog, or why no
    // dialog could show.
    FilesChosen(Result<Vec<PathBuf>, FileDialogError>),
    // Why: the open PDF's bytes, none when the Drive did not answer them.
    PdfFetched {
        source: PdfSource,
        bytes: Option<Vec<u8>>,
    },
    PdfRendered,
    Live(super::live_frame::LiveHeard),
    Downloaded {
        name: String,
        bytes: Option<Vec<u8>>,
    },
    // Why: what a thumbnail ask came back with, none when it failed or ran
    // out of time; and the wake a retry waited for.
    Thumb {
        key: crate::platform::thumbs::ThumbKey,
        answer: Option<systemprompt_drive::client::DriveThumbnail>,
    },
    ThumbDue,
    DownloadMissing,
}

pub(crate) fn choose_files(app: &mut LiveApp) {
    app.push(Effect::DriveUi(DriveUiEffect::ChooseFiles));
}

fn chosen(app: &mut LiveApp, paths: &[PathBuf]) {
    let folder = app
        .drive
        .section
        .folder()
        .and_then(|id| DocumentFolderId::try_new(id.0.clone()).ok());
    let jobs = app
        .drive
        .actions
        .uploads
        .enqueue(paths, folder.as_ref(), None);
    super::super::port::uploads_began(app, &jobs);
    for job in jobs {
        app.push(Effect::DriveUpload(job));
    }
}

fn downloaded(app: &mut LiveApp, name: &str, bytes: Option<&Vec<u8>>) {
    let Some(bytes) = bytes else {
        let problem = DriveProblem::Instance(InstanceFault::Answer(None));
        answer(
            app,
            DriveAnswer::Refused {
                asked: DriveAsked::Download,
                problem,
            },
        );
        return;
    };
    let request = SaveRequest {
        title: name.to_owned(),
        file_name: name.to_owned(),
        directory: None,
    };
    platform_requests::save(app, request, Arc::from(bytes.clone()));
}

pub fn on_event(app: &mut LiveApp, event: &DriveUiEvent) {
    match event {
        DriveUiEvent::WatchDue(round) => watch::due(app, *round),
        DriveUiEvent::FilesChosen(Ok(paths)) => chosen(app, paths),
        DriveUiEvent::FilesChosen(Err(error)) => {
            tracing::warn!(%error, "no file dialog could show for an upload");
        },
        DriveUiEvent::PdfFetched {
            source,
            bytes: Some(bytes),
        } => {
            let jobs = app.drive.ui.pdf.fetched(source, bytes.clone());
            desks::pdf_jobs(app, jobs);
        },
        DriveUiEvent::PdfFetched {
            source,
            bytes: None,
        } => {
            app.drive.ui.pdf.fetch_failed(source, PdfFault::Engine);
        },
        DriveUiEvent::PdfRendered => rendered(app),
        DriveUiEvent::Live(heard) => super::live_frame::on_event(app, heard.clone()),
        DriveUiEvent::Downloaded { name, bytes } => downloaded(app, name, bytes.as_ref()),
        DriveUiEvent::Thumb { key, answer } => {
            super::thumb_ask::heard(app, key.clone(), answer.as_ref());
        },
        DriveUiEvent::ThumbDue => super::thumb_ask::due(app),
        DriveUiEvent::DownloadMissing => super::browser::download_missing(app),
    }
}

fn rendered(app: &mut LiveApp) {
    let done = link()
        .and_then(|link| link.services.held.pdf.lock().ok())
        .and_then(|held| held.as_ref().map(PdfWorker::drain))
        .unwrap_or_default();
    for answer in done {
        let jobs = app.drive.ui.pdf.rendered(answer);
        desks::pdf_jobs(app, jobs);
    }
}

fn render(link: &'static ServiceLink, jobs: Vec<PdfJob>) {
    let Ok(mut held) = link.services.held.pdf.lock() else {
        return;
    };
    if held.is_none() {
        let wake = move || link.post(Event::DriveUi(DriveUiEvent::PdfRendered));
        match PdfWorker::spawn(PdfiumRaster::default, wake) {
            Ok(worker) => *held = Some(worker),
            Err(error) => tracing::warn!(%error, "the PDF render thread did not start"),
        }
    }
    if held.as_ref().is_none_or(|worker| !worker.send(jobs)) {
        tracing::warn!("the PDF pages were not handed to the render thread");
    }
}

fn fetch(
    link: &'static ServiceLink,
    (document, revision, source): (DocumentId, Option<DocumentRevisionId>, PdfSource),
) {
    link.spawn_task("pdf fetch", async move {
        let bytes = match link.services.person.client(&link.services.drive) {
            Ok(client) => client
                .content(&document, ContentFormat::Stored, revision.as_ref())
                .await
                .map(|read| read.bytes)
                .map_err(|error| tracing::warn!(%error, "the PDF was not read"))
                .ok(),
            Err(_) => None,
        };
        link.post(Event::DriveUi(DriveUiEvent::PdfFetched { source, bytes }));
    });
}

pub fn run(link: &'static ServiceLink, effect: DriveUiEffect) {
    match effect {
        DriveUiEffect::Watch { round, after } => {
            link.follow_task("drive watch wake", async move {
                tokio::time::sleep(after).await;
                link.post(Event::DriveUi(DriveUiEvent::WatchDue(round)));
            });
        },
        DriveUiEffect::ChooseFiles => link.handle.update(|_: &mut LiveApp, tx: &mut Tx| {
            tx.open_files(
                FileDialogOptions::default(),
                |app: &mut LiveApp, result, _: &mut Tx| {
                    let answer = result.map(Option::unwrap_or_default);
                    app.on(Event::DriveUi(DriveUiEvent::FilesChosen(answer)));
                    settle(app);
                },
            );
        }),
        DriveUiEffect::Copy(text) => link.handle.update(move |_: &mut LiveApp, tx: &mut Tx| {
            tx.copy(text);
        }),
        DriveUiEffect::Paste => link.handle.update(|_: &mut LiveApp, tx: &mut Tx| {
            tx.read_clipboard(|app: &mut LiveApp, content, _: &mut Tx| {
                pasted(app, content.text());
                settle(app);
            });
        }),
        DriveUiEffect::PdfFetch {
            document,
            revision,
            source,
        } => fetch(link, (document, revision, source)),
        DriveUiEffect::PdfJobs(jobs) => render(link, jobs),
        DriveUiEffect::Live(call) => super::live_frame::run(link, call),
        DriveUiEffect::Download { document, name } => download(link, document, name),
        DriveUiEffect::Export {
            document,
            name,
            format,
        } => super::super::actions::run_export(link, (document, name, format)),
        DriveUiEffect::Thumb { key, document } => super::thumb_run::run(link, key, document),
        DriveUiEffect::ThumbWait { after } => {
            link.follow_task("thumb wake", async move {
                tokio::time::sleep(after).await;
                link.post(Event::DriveUi(DriveUiEvent::ThumbDue));
            });
        },
    }
}

fn download(link: &'static ServiceLink, document: DocumentId, name: String) {
    link.spawn_task("document download", async move {
        let read = match link.services.person.client(&link.services.drive) {
            Ok(client) => Some(client.content(&document, ContentFormat::Stored, None).await),
            Err(_) => None,
        };
        if matches!(
            read,
            Some(Err(systemprompt_drive::DriveError::NotFound { .. }))
        ) {
            link.post(Event::DriveUi(DriveUiEvent::DownloadMissing));
            return;
        }
        let bytes = read.and_then(|read| {
            read.map(|read| read.bytes)
                .map_err(|error| tracing::warn!(%error, "the document was not read to save"))
                .ok()
        });
        link.post(Event::DriveUi(DriveUiEvent::Downloaded { name, bytes }));
    });
}
