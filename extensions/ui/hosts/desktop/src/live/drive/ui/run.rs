//! What the Drive's views ask of the system beside the client calls: the
//! watch's timer and the files chosen to upload.

use std::path::PathBuf;
use std::time::Duration;

use systemprompt_identifiers::DocumentFolderId;
use systemprompt_ui_views::components::theme::rune::{FileDialogOptions, Tx};
use systemprompt_ui_views::drive::browser::BrowserScope;

use super::super::super::runner::{ServiceLink, settle};
use super::super::super::{Effect, Event, LiveApp};
use super::watch;

/// What the Drive's views ask of the system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriveUiEffect {
    // Why: `round` is the wait it answers, so a superseded wait drops.
    Watch { round: u64, after: Duration },
    ChooseFiles,
}

/// What the system answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DriveUiEvent {
    WatchDue(u64),
    // Why: the files, none when the person closed the dialog, or why no
    // dialog could show.
    FilesChosen(Result<Vec<PathBuf>, String>),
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
    }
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
    }
}
