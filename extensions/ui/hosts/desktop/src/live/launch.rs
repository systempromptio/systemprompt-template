//! Opening the live window: the runtime and the services first, then the window
//! at the size and state it was left in and the feeds that keep it current.
//!
//! The caller runs the app (through the platform layer) and then stops the
//! services with [`Stopper::stop`]; the window saves itself as it closes.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use systemprompt_ui_views::components::theme::UiTheme;
use systemprompt_ui_views::components::theme::rune::{App, AppSpec, KeyEvent, Tx, WindowGeometry};
use systemprompt_ui_views::frame::{FrameIntent, FrameOffers, frame_key_with};
use tokio::runtime::Runtime;

use crate::headless::deeplink::{self, LaunchRequest, is_link};

use super::paths::LivePaths;
use super::runner::{self, ServiceLink, settle};
use super::services::Services;
use super::start_error::StartError;
use super::{Drafts, LiveApp, Prefs, Start, destinations, intents, links, view};

const RUNTIME_THREAD: &str = "harness-runtime";
const RUNTIME_DRAIN: Duration = Duration::from_secs(2);

#[derive(Debug, thiserror::Error)]
#[error("the async runtime did not start: {0}")]
pub struct RuntimeStartError(#[from] std::io::Error);

/// Why the live window could not be opened.
#[derive(Debug, thiserror::Error)]
pub enum LaunchError {
    #[error(transparent)]
    Runtime(#[from] RuntimeStartError),
    #[error(transparent)]
    Services(#[from] StartError),
    #[error("the live app was opened twice")]
    Twice,
}

pub fn start_runtime(thread_name: &str) -> Result<Runtime, RuntimeStartError> {
    Ok(tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_name(thread_name)
        .build()?)
}

static START: OnceLock<Start> = OnceLock::new();

fn init() -> LiveApp {
    LiveApp::new(START.get().cloned().unwrap_or_default())
}

// Why: Rune runs poll after every handler in the frame that ran it, so an
// effect a press queued goes out in the same frame.
// Why: an element's key handlers run only along the focused element's
// path, so with nothing focused (after Escape leaves a page, or before the
// first press) the window's chords and the open page's keys arrive here and
// reach the same tables.
fn unfocused_key(app: &mut LiveApp, ev: &KeyEvent, _: &mut Tx) -> bool {
    if app.gate.is_some() || app.needs_sign_in() {
        return false;
    }
    let offers = FrameOffers {
        instance: app.active_instance().is_some(),
        key_review: app.key_awaits_review(),
        ..FrameOffers::ALL
    };
    let tab = app.current().cloned();
    frame_key_with(app, ev, offers, tab.as_ref(), intents::frame) || destinations::page_key(app, ev)
}

fn poll(app: &mut LiveApp, now: f64, tx: &mut Tx) -> bool {
    super::scheduled::follow_form(app, chrono::Utc::now());
    settle(app);
    let focused = crate::platform::window_focused();
    if focused && !app.work.focused {
        super::work::reduce::refresh_proposals(app);
        super::drive::ui::focused(app);
    }
    app.work.focused = focused;
    super::drive::ui::serve_live_frame(app, now);
    super::motion::send(app, now, tx)
}

// Why: the size kept is the restored one; a maximised or full-screen window
// keeps the size it returns to.
fn geometry(app: &mut LiveApp, g: WindowGeometry, _: &mut Tx) -> bool {
    app.window.maximised = g.maximized;
    if g.scale_factor > 0.0 {
        super::drive::ui::pdf_pixel_ratio(app, g.scale_factor);
    }
    let (w, h) = g.physical_size;
    if g.scale_factor > 0.0 && w > 0 && h > 0 && !g.maximized && !g.full_screen {
        let scale = g.scale_factor;
        app.window.frame.width = (f64::from(w) / scale) as f32;
        app.window.frame.height = (f64::from(h) / scale) as f32;
    }
    false
}

fn save(app: &mut LiveApp, _: &mut Tx) {
    if let Some(link) = runner::link() {
        // Why: a window that cannot be saved opens at its first size next
        // time; nothing else is lost, so the failure is only logged.
        if let Err(error) = app.prefs().save(&link.services.paths.window_file()) {
            tracing::warn!(%error, "the window size could not be saved");
        }
        // Why: drafts that cannot be saved are lost with the window, so the
        // failure is logged rather than dropped.
        if let Err(error) = app
            .drafts_to_save()
            .save(&link.services.paths.drafts_file())
        {
            tracing::warn!(%error, "the unsent drafts could not be saved");
        }
    }
}

// Why: a link comes from outside the app, so one that does not parse for
// this build's scheme is logged and goes no further.
fn url_opened(app: &mut LiveApp, url: &str, tx: &mut Tx) {
    let scheme = systemprompt_harness_brand::identity().scheme();
    match deeplink::parse(scheme, url) {
        Ok(link) => links::open_link(app, link, tx),
        Err(error) => tracing::info!(%error, "a link to the app was not understood"),
    }
    settle(app);
}

// Why: the tray's New session, as the sidebar's.
pub fn new_session(app: &mut LiveApp, _: &mut Tx) {
    intents::frame(app, FrameIntent::NewSession);
}

// Why: Rune's flags reach the window as they are; what a launch adds is
// the directory to open (an existing one, not the value of a flag) and its
// links, which are the app's and not Rune's.
pub fn launch_request(scheme: &str, rune: Vec<String>) -> (LaunchRequest, Vec<String>) {
    let mut request = LaunchRequest::default();
    let mut flags = Vec::with_capacity(rune.len());
    for argument in rune {
        let after_flag = flags
            .last()
            .is_some_and(|f: &String| f.starts_with('-') && !f.contains('='));
        if is_link(scheme, &argument) {
            request.links.push(argument);
        } else if request.directory.is_none()
            && !after_flag
            && !argument.starts_with('-')
            && Path::new(&argument).is_dir()
        {
            request.directory = Some(argument.into());
        } else {
            flags.push(argument);
        }
    }
    (request, flags)
}

// Why: the project a launch opens on: the directory it names, else the one
// the last window had. The home directory is never one: earlier builds
// saved it as the project, and the engine then read all of it (NF-37).
#[must_use]
pub fn first_project(
    asked: Option<PathBuf>,
    saved: Option<PathBuf>,
    home: &Path,
) -> Option<PathBuf> {
    asked
        .filter(|p| p.is_dir())
        .or_else(|| saved.filter(|p| p.is_dir() && p.as_path() != home))
}

systemprompt_ui_views::components::opaque_debug!(Stopper);

/// What stops the services once the window has gone.
pub struct Stopper {
    runtime: Runtime,
    link: &'static ServiceLink,
}

impl Stopper {
    pub fn stop(self) {
        self.runtime.block_on(self.link.services.shutdown());
        self.runtime.shutdown_timeout(RUNTIME_DRAIN);
    }
}

// Why: core's reqwest needs the TLS provider installed first (the platform
// layer's `before_window` does). Rune's open-URL hook delivers the launch
// links from the arguments, a later launch and macOS itself, so they are not
// acted on here.
pub fn open(
    theme: &'static UiTheme,
    rune: Vec<String>,
    request: &LaunchRequest,
    data_root: Option<PathBuf>,
    inactive: bool,
) -> Result<(App<LiveApp>, Stopper), LaunchError> {
    let identity = systemprompt_harness_brand::identity();
    let runtime = start_runtime(RUNTIME_THREAD)?;
    let home = dirs::home_dir().unwrap_or_else(|| identity.data_root());
    let paths = LivePaths::under(
        data_root.unwrap_or_else(|| identity.data_root()),
        home.clone(),
    );
    let services = {
        let _entered = runtime.enter();
        Services::start(identity, paths)?
    };
    let prefs = Prefs::load(&services.paths.window_file());
    let start = Start {
        accounts: services.accounts.snapshot(),
        project: first_project(
            request.project_directory(identity.scheme()),
            prefs.project.clone(),
            &home,
        ),
        default_instance: identity.default_instance().map(str::to_owned),
        prefs: prefs.clone(),
        drafts: Drafts::load(&services.paths.drafts_file()),
        update: super::update::policy::of(identity),
    };
    if START.set(start).is_err() {
        return Err(LaunchError::Twice);
    }
    let spec = AppSpec::new(identity.display_name(), prefs.size(), init, view::view);
    let app = App::new(AppSpec {
        fonts: theme.fonts(),
        families: theme.families(),
        poll: Some(poll),
        on_key: Some(unfocused_key),
        ..spec
    })
    .args(rune)
    .maximized(prefs.maximised())
    .on_window_geometry(geometry)
    .on_open_url(url_opened)
    .on_close(save)
    .on_quit(save);
    // Why: a driven copy opens without taking the keyboard from whatever
    // the person at the machine is working in.
    let app = if inactive { app.open_inactive() } else { app };
    let applied = crate::platform::appearance::follow(
        &app.handle(),
        crate::platform::appearance::NONE,
        prefs.scheme.into(),
    );
    let link = runner::connect(services, runtime.handle().clone(), app.handle(), applied)?;
    link.follow();
    super::remote::watch(link);
    super::update::run::start(link);
    Ok((app, Stopper { runtime, link }))
}
