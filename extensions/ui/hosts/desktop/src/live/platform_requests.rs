//! The window's platform requests in the host loop.
//!
//! Saving a document where the person
//! chooses, choosing a folder, Present full screen, keeping the computer awake,
//! files dropped onto the window and a notification's click. The reducer asks
//! with [`PlatformEffect`]s and hears back through [`PlatformEvent`]s, so it is
//! tested without a window; [`run`] carries each effect out through the
//! window's own `Tx` or handle.

use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use systemprompt_engine::store::SessionId;
use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Tx};

use super::runner::{ServiceLink, settle};
use super::{Effect, Event, LiveApp};
use crate::platform::file_drop::{DropUpload, FileDrop};
use crate::platform::folder_picker::{self, FolderRequest};
use crate::platform::full_screen::{self, Present, PresentEnd, PresentKey};
use crate::platform::keep_awake::{AwakeAsk, Hold, KeepAwake};
use crate::platform::notify_click::{ClickStep, Notice, route};
use crate::platform::save_dialog::{self, SaveOutcome, SaveRequest};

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
    // Why: a notification's click brings the window forward, step by step.
    Forward(Vec<ClickStep>),
}

/// How a save ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveEnd {
    Saved(PathBuf),
    Cancelled,
    Failed(String),
}

/// What the system reports back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlatformEvent {
    Saved(SaveEnd),
    // Why: a folder, `None` when the person closed the dialog, or why no
    // dialog could show.
    FolderChosen(Result<Option<PathBuf>, String>),
    FilesDropped(Vec<PathBuf>),
    FullScreenChanged(bool),
    NoticeClicked(Notice),
}

/// The platform requests' state: full screen, Present, the keep-awake
/// leases, and the last answers the views read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlatformState {
    pub full_screen: bool,
    pub present: Option<Present>,
    pub awake: KeepAwake,
    pub saving: bool,
    pub saved: Option<SaveEnd>,
    pub choosing: bool,
    pub folder: Option<Result<Option<PathBuf>, String>>,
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
            if let SaveEnd::Failed(reason) = &end {
                tracing::warn!(%reason, "the document was not saved");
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
                for job in app.drive.actions.uploads.dropped(&upload) {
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
        PlatformEvent::NoticeClicked(notice) => notice_clicked(app, &notice),
    }
}

fn notice_clicked(app: &mut LiveApp, notice: &Notice) {
    let (window, runs): (Vec<ClickStep>, Vec<ClickStep>) = route(notice)
        .into_iter()
        .partition(|step| !matches!(step, ClickStep::OpenRun { .. }));
    ask(app, PlatformEffect::Forward(window));
    for step in runs {
        if let ClickStep::OpenRun { run, .. } = step {
            open_run(app, &run);
        }
    }
}

// Why: a run's id names its session; before sign-in it opens once the list
// arrives, as a link's session does.
fn open_run(app: &mut LiveApp, run: &str) {
    let Ok(session) = SessionId::parse(run) else {
        tracing::warn!(%run, "a notification named a run that is no session");
        return;
    };
    if app.live {
        app.select(session);
    } else {
        app.restore = Some(session);
    }
}

static HOLD: LazyLock<Mutex<Hold>> = LazyLock::new(|| Mutex::new(Hold::default()));

fn post(link: &'static ServiceLink, event: PlatformEvent) {
    link.post(Event::Platform(event));
}

fn heard(app: &mut LiveApp, event: PlatformEvent) {
    app.on(Event::Platform(event));
    settle(app);
}

fn saved(link: &'static ServiceLink, outcome: SaveOutcome, bytes: Arc<[u8]>) {
    match outcome {
        SaveOutcome::Chosen(path) => {
            link.runtime.spawn_blocking(move || {
                let end = match save_dialog::write(&path, &bytes) {
                    Ok(()) => SaveEnd::Saved(path),
                    Err(error) => SaveEnd::Failed(error.to_string()),
                };
                post(link, PlatformEvent::Saved(end));
            });
        },
        SaveOutcome::Closed => post(link, PlatformEvent::Saved(SaveEnd::Cancelled)),
        SaveOutcome::Unavailable(reason) => {
            post(link, PlatformEvent::Saved(SaveEnd::Failed(reason)));
        },
    }
}

fn forward(link: &'static ServiceLink, steps: &[ClickStep]) {
    for step in steps {
        match step {
            // Why: Rune's focus restores a minimized window as it focuses.
            ClickStep::Restore | ClickStep::Focus => link.handle.focus(),
            ClickStep::Show => link.handle.show(),
            ClickStep::OpenRun { .. } => {},
        }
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
                folder_picker::ask(tx, &request, |app: &mut LiveApp, outcome, _: &mut Tx| {
                    heard(app, PlatformEvent::FolderChosen(outcome.into_result()));
                });
            });
        },
        PlatformEffect::FullScreen(full) => {
            link.handle.update(move |_: &mut LiveApp, tx: &mut Tx| {
                full_screen::apply(tx, Some(full));
            });
        },
        PlatformEffect::KeepAwake(awake) => {
            let mut hold = HOLD.lock().unwrap_or_else(PoisonError::into_inner);
            if let Err(error) = hold.apply(awake) {
                tracing::warn!(%error, "the computer could not be kept awake");
            }
        },
        PlatformEffect::Forward(steps) => forward(link, &steps),
    }
}
