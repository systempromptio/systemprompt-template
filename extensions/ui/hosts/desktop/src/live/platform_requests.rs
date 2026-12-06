//! The window's platform requests in the host loop.
//!
//! Saving a document where the person chooses, choosing a folder, Present
//! full screen, keeping the computer awake and files dropped onto the window.
//! The reducer asks with [`PlatformEffect`]s and hears back through
//! [`PlatformEvent`]s, so it is tested without a window; [`run`] carries each
//! effect out through the window's own `Tx` or handle.

use std::path::PathBuf;
use std::sync::{Arc, PoisonError};

use systemprompt_ui_views::components::theme::rune::{
    FileDialogError, FileDialogResult, Key, KeyEvent, Tx,
};

use super::runner::{ServiceLink, settle};
use super::{Effect, Event, LiveApp};
use crate::platform::file_drop::{DropUpload, FileDrop};
use crate::platform::folder_picker::{self, FolderRequest};
use crate::platform::full_screen::{self, Present, PresentEnd, PresentKey};
use crate::platform::keep_awake::{AwakeAsk, KeepAwake};
use crate::platform::save_dialog::{self, SaveError, SaveRequest};

// Why: the keep-awake lease Present takes, beside the runs' own ids.
const PRESENT_LEASE: &str = "present";

/// What the reducer asks of the system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlatformEffect {
    Save {
        request: SaveRequest,
        bytes: Arc<[u8]>,
    },
    ChooseFolder(FolderRequest),
    FullScreen(bool),
    KeepAwake(AwakeAsk),
}

/// How a save ended.
#[derive(Debug, Clone)]
pub enum SaveEnd {
    Saved(PathBuf),
    Cancelled,
    Failed(SaveError),
}

/// What the system reports back.
#[derive(Debug, Clone)]
pub enum PlatformEvent {
    Saved(SaveEnd),
    FolderChosen(Result<Option<PathBuf>, FileDialogError>),
    FilesDropped(Vec<PathBuf>),
    FullScreenChanged(bool),
}

/// The platform requests' state: full screen, Present, the keep-awake
/// leases, and the last answers the views read.
#[derive(Debug, Clone, Default)]
pub struct PlatformState {
    pub full_screen: bool,
    pub present: Option<Present>,
    pub awake: KeepAwake,
    pub saving: bool,
    pub saved: Option<SaveEnd>,
    pub choosing: bool,
    pub folder: Option<Result<Option<PathBuf>, FileDialogError>>,
    pub drop: FileDrop,
    pub upload: Option<DropUpload>,
}

fn ask(app: &mut LiveApp, effect: PlatformEffect) {
    app.push(Effect::Platform(effect));
}

fn lease(app: &mut LiveApp, ask_for: Option<AwakeAsk>) {
    if let Some(awake) = ask_for {
        ask(app, PlatformEffect::KeepAwake(awake));
    }
}

pub fn save(app: &mut LiveApp, request: SaveRequest, bytes: Arc<[u8]>) {
    if app.platform.saving {
        return;
    }
    app.platform.saving = true;
    app.platform.saved = None;
    ask(app, PlatformEffect::Save { request, bytes });
}

pub fn choose_folder(app: &mut LiveApp, request: FolderRequest) {
    if app.platform.choosing {
        return;
    }
    app.platform.choosing = true;
    app.platform.folder = None;
    ask(app, PlatformEffect::ChooseFolder(request));
}

pub fn keep_awake(app: &mut LiveApp, run: &str, on: bool) {
    let awake = &mut app.platform.awake;
    let asked = if on {
        awake.started(run)
    } else {
        awake.ended(run)
    };
    lease(app, asked);
}

pub fn present(app: &mut LiveApp, on: bool) {
    match (on, app.platform.present.is_some()) {
        (true, false) => {
            let (present, full) = Present::begin(app.platform.full_screen);
            app.platform.present = Some(present);
            if let Some(full) = full {
                ask(app, PlatformEffect::FullScreen(full));
            }
            let asked = app.platform.awake.started(PRESENT_LEASE);
            lease(app, asked);
        },
        (false, true) => end_present(app, PresentEnd::Released),
        _ => {},
    }
}

pub fn present_key(app: &mut LiveApp, key: PresentKey) -> bool {
    match (app.platform.present.is_some(), Present::key(key)) {
        (true, Some(why)) => {
            end_present(app, why);
            true
        },
        _ => false,
    }
}

fn end_present(app: &mut LiveApp, why: PresentEnd) {
    let Some(present) = app.platform.present.take() else {
        return;
    };
    if let Some(full) = present.end(why) {
        ask(app, PlatformEffect::FullScreen(full));
    }
    let asked = app.platform.awake.ended(PRESENT_LEASE);
    lease(app, asked);
}

// Why: the window is going; Present ends and every hold is let go before
// the app quits.
pub fn quitting(app: &mut LiveApp) {
    end_present(app, PresentEnd::Closed);
    let asked = app.platform.awake.clear();
    lease(app, asked);
}

// Why: Escape ends a Present under way; any other key passes on.
pub fn escape(app: &mut LiveApp, ev: &KeyEvent) -> bool {
    matches!(ev.key, Key::Escape) && present_key(app, PresentKey::Escape)
}

pub fn on_platform(app: &mut LiveApp, event: PlatformEvent) {
    match event {
        PlatformEvent::Saved(end) => {
            if let SaveEnd::Failed(error) = &end {
                tracing::warn!(%error, "the document was not saved");
                super::drive::ui::save_failed(app);
            }
            app.platform.saving = false;
            app.platform.saved = Some(end);
        },
        PlatformEvent::FolderChosen(result) => {
            app.platform.choosing = false;
            app.platform.folder = Some(result);
        },
        PlatformEvent::FilesDropped(paths) => {
            let target = app.platform.drop.target().cloned();
            app.platform.upload = app.platform.drop.dropped(target.as_ref(), &paths);
            if let Some(upload) = app.platform.upload.clone() {
                let jobs = app.drive.actions.uploads.dropped(&upload);
                super::drive::port::uploads_began(app, &jobs);
                for job in jobs {
                    app.push(Effect::DriveUpload(job));
                }
            }
        },
        PlatformEvent::FullScreenChanged(full) => {
            app.platform.full_screen = full;
            let ended = app
                .platform
                .present
                .as_mut()
                .and_then(|present| present.observe(full));
            if let Some(why) = ended {
                end_present(app, why);
            }
        },
    }
}

fn post(link: &'static ServiceLink, event: PlatformEvent) {
    link.post(Event::Platform(event));
}

fn heard(app: &mut LiveApp, event: PlatformEvent) {
    app.on(Event::Platform(event));
    settle(app);
}

fn saved(link: &'static ServiceLink, result: FileDialogResult, bytes: Arc<[u8]>) {
    match result {
        Ok(Some(path)) => {
            link.blocking_task("save file", move || {
                let end = match save_dialog::write(&path, &bytes) {
                    Ok(()) => SaveEnd::Saved(path),
                    Err(error) => SaveEnd::Failed(error),
                };
                post(link, PlatformEvent::Saved(end));
            });
        },
        Ok(None) => post(link, PlatformEvent::Saved(SaveEnd::Cancelled)),
        Err(error) => {
            post(link, PlatformEvent::Saved(SaveEnd::Failed(error.into())));
        },
    }
}

pub fn run(link: &'static ServiceLink, effect: PlatformEffect) {
    match effect {
        PlatformEffect::Save { request, bytes } => {
            link.handle.update(move |_: &mut LiveApp, tx: &mut Tx| {
                save_dialog::ask(tx, &request, move |_: &mut LiveApp, outcome, _: &mut Tx| {
                    saved(link, outcome, bytes);
                });
            });
        },
        PlatformEffect::ChooseFolder(request) => {
            link.handle.update(move |_: &mut LiveApp, tx: &mut Tx| {
                folder_picker::ask(tx, &request, |app: &mut LiveApp, result, _: &mut Tx| {
                    heard(app, PlatformEvent::FolderChosen(result));
                });
            });
        },
        PlatformEffect::FullScreen(full) => {
            link.handle.update(move |_: &mut LiveApp, tx: &mut Tx| {
                full_screen::apply(tx, Some(full));
            });
        },
        PlatformEffect::KeepAwake(awake) => {
            let mut hold = link.hold.lock().unwrap_or_else(PoisonError::into_inner);
            if let Err(error) = hold.apply(awake) {
                tracing::warn!(%error, "the computer could not be kept awake");
            }
        },
    }
}
