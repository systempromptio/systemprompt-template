//! Opening the live window: the runtime and the services first, then the
//! window at the size and state it was left in and the feeds that keep it
//! current. The caller runs the app (through the platform layer) and then
//! stops the services with [`Stopper::stop`]; the window saves itself as it
//! closes.

use std::sync::OnceLock;
use std::time::Duration;

use systemprompt_ui_views::components::theme::UiTheme;
use systemprompt_ui_views::components::theme::rune::{App, AppSpec, Tx, WindowGeometry};
use systemprompt_ui_views::frame::FrameIntent;
use tokio::runtime::Runtime;

use super::paths::LivePaths;
use super::runner::{self, Link, settle};
use super::services::Services;
use super::{LiveApp, Prefs, Start, intents, view};

const RUNTIME_THREAD: &str = "harness-runtime";
const RUNTIME_DRAIN: Duration = Duration::from_secs(2);

static START: OnceLock<Start> = OnceLock::new();

fn init() -> LiveApp {
    LiveApp::new(START.get().cloned().unwrap_or_default())
}

// Why: Rune runs poll after every handler in the frame that ran it, so an
// effect a press queued goes out in the same frame.
fn poll(app: &mut LiveApp, _: f64, _: &mut Tx) -> bool {
    settle(app);
    false
}

// Why: the size kept is the restored one; a maximised or full-screen window
// keeps the size it returns to.
fn geometry(app: &mut LiveApp, g: WindowGeometry, _: &mut Tx) -> bool {
    app.window.maximised = g.maximized;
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
        // Why: discard-ok: a window that cannot be saved opens at its first
        // size next time; nothing else is lost.
        drop(app.prefs().save(&link.services.paths.window_file()));
    }
}

// Why: the tray's New session, as the sidebar's.
pub fn new_session(app: &mut LiveApp, _: &mut Tx) {
    intents::frame(app, FrameIntent::NewSession);
}

/// What stops the services once the window has gone.
pub struct Stopper {
    runtime: Runtime,
    link: &'static Link,
}

impl Stopper {
    pub fn stop(self) {
        self.runtime.block_on(self.link.services.shutdown());
        self.runtime.shutdown_timeout(RUNTIME_DRAIN);
    }
}

/// Builds the live app, ready to run: the services started, the window
/// spec at its saved size, the feeds following. The TLS provider must be
/// installed first (the platform layer's `before_window` does).
pub fn open(theme: &'static UiTheme, rune: Vec<String>) -> Result<(App<LiveApp>, Stopper), String> {
    let identity = systemprompt_harness_brand::identity();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_name(RUNTIME_THREAD)
        .build()
        .map_err(|e| format!("the async runtime did not start: {e}"))?;
    let home = dirs::home_dir().unwrap_or_else(|| identity.data_root());
    let paths = LivePaths::under(identity.data_root(), home.clone());
    let services = {
        let _entered = runtime.enter();
        Services::start(identity, paths).map_err(|e| e.to_string())?
    };
    let prefs = Prefs::load(&services.paths.window_file());
    let start = Start {
        accounts: services.accounts.snapshot(),
        project: prefs.project.clone().filter(|p| p.is_dir()).unwrap_or(home),
        default_instance: identity.default_instance().map(str::to_owned),
        prefs: prefs.clone(),
    };
    START
        .set(start)
        .map_err(|_| "the live app was opened twice".to_owned())?;
    let spec = AppSpec::new(identity.display_name(), prefs.size(), init, view::view);
    let app = App::new(AppSpec {
        fonts: theme.fonts(),
        families: theme.families(),
        poll: Some(poll),
        ..spec
    })
    .args(rune)
    .maximized(prefs.maximised())
    .on_window_geometry(geometry)
    .on_close(save)
    .on_quit(save);
    let link = runner::connect(services, runtime.handle().clone(), app.handle())?;
    link.follow();
    Ok((app, Stopper { runtime, link }))
}
