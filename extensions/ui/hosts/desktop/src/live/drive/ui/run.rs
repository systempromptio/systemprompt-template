//! What the Drive's views ask of the system beside the client calls: the
//! watch's timer and the files chosen to upload.

use std::path::PathBuf;
use std::time::Duration;

use std::sync::Mutex;

use systemprompt_drive::client::ContentFormat;
use systemprompt_identifiers::{DocumentFolderId, DocumentId, DocumentRevisionId};
use systemprompt_ui_views::components::theme::rune::{FileDialogOptions, Tx};
use systemprompt_ui_views::drive::browser::BrowserScope;

use super::super::super::runner::{ServiceLink, settle};
use super::super::super::{Effect, Event, LiveApp};
use super::super::sheet::pasted;
use super::{desks, watch};
use crate::platform::pdf::pages::{PdfJob, PdfSource};
use crate::platform::pdf::raster::PdfFault;
use crate::platform::pdf::worker::{PdfWorker, PdfiumRaster};

// Why: one render thread per process, started on the first PDF page asked.
static WORKER: Mutex<Option<PdfWorker>> = Mutex::new(None);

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
}

/// What the system answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DriveUiEvent {
    WatchDue(u64),
    // Why: the files, none when the person closed the dialog, or why no
    // dialog could show.
    FilesChosen(Result<Vec<PathBuf>, String>),
    // Why: the open PDF's bytes, none when the Drive did not answer them.
    PdfFetched {
        source: PdfSource,
        bytes: Option<Vec<u8>>,
    },
    PdfRendered,
    Live(super::live_frame::LiveHeard),
}

pub(crate) fn choose_files(app: &mut LiveApp) {
    app.push(Effect::DriveUi(DriveUiEffect::ChooseFiles));
}

fn chosen(app: &mut LiveApp, paths: &[PathBuf]) {
    let folder = match &app.drive.ui.browser.scope {
        BrowserScope::Folder { id, .. } => DocumentFolderId::try_new(id.0.clone()).ok(),
        _ => None,
    };
    for job in app
        .drive
        .actions
        .uploads
        .enqueue(paths, folder.as_ref(), None)
    {
        app.push(Effect::DriveUpload(job));
    }
}

pub fn on_event(app: &mut LiveApp, event: &DriveUiEvent) {
    match event {
        DriveUiEvent::WatchDue(round) => watch::due(app, *round),
        DriveUiEvent::FilesChosen(Ok(paths)) => chosen(app, paths),
        DriveUiEvent::FilesChosen(Err(reason)) => {
            tracing::warn!(%reason, "no file dialog could show for an upload");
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
    }
}

fn rendered(app: &mut LiveApp) {
    let done = WORKER
        .lock()
        .ok()
        .and_then(|held| held.as_ref().map(PdfWorker::drain))
        .unwrap_or_default();
    for answer in done {
        let jobs = app.drive.ui.pdf.rendered(answer);
        desks::pdf_jobs(app, jobs);
    }
}

fn render(link: &'static ServiceLink, jobs: Vec<PdfJob>) {
    let Ok(mut held) = WORKER.lock() else {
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
    link.runtime.spawn(async move {
        let bytes = match link.services.drive.client() {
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
            link.runtime.spawn(async move {
                tokio::time::sleep(after).await;
                link.post(Event::DriveUi(DriveUiEvent::WatchDue(round)));
            });
        },
        DriveUiEffect::ChooseFiles => link.handle.update(|_: &mut LiveApp, tx: &mut Tx| {
            tx.open_files(
                FileDialogOptions::default(),
                |app: &mut LiveApp, result, _: &mut Tx| {
                    let answer = result
                        .map(Option::unwrap_or_default)
                        .map_err(|error| error.to_string());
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
    }
}
