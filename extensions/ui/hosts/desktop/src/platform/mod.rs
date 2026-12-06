//! The native host: everything the desktop window needs from the operating
//! system that is not a view.
//!
//! `cfg(target_os)` appears only in this module tree; each system has its own
//! file with the same functions.
//!
//! Public surface, in the order `main` calls it. A headless run (`--snap`,
//! `--tree`, `--script`, the in-process tour) calls none of it: ask
//! [`is_window_run`] first.
//!
//! 1. `is_window_run(rune_args: &[String]) -> bool`: whether these Rune flags
//!    open a real window. Call before anything below.
//! 2. `before_window(identity: &'static Identity, own_root: Option<&Path>) ->
//!    WindowStart`: before the `App` is built. Picks the display server
//!    (Wayland, or X11 when Wayland cannot draw pointer shapes or is forced
//!    off), installs the log file and the rustls crypto provider, names the app
//!    to the desktop (app id, icon on the window, taskbar, dock and switcher),
//!    names the link scheme and claims the single instance. With `own_root`
//!    (the host's `--data-root`) the log goes under that root and no single
//!    instance is claimed. `WindowStart::Relaunched(code)`: this process re-ran
//!    itself on X11 and must exit with `code`. `WindowStart::AlreadyRunning`:
//!    another process of the app took this launch; exit 0.
//!    `WindowStart::Primary(session)`: go on, and keep `session` alive until
//!    [`run`] returns.
//! 3. `window(app: App<S>, theme: &'static UiTheme, titlebar: Option<f32>,
//!    menus: Vec<MenuItem<S>>) -> App<S>`: when building the window spec, after
//!    `App::new`. Native window controls and title-bar behaviour per system,
//!    the renderer (GPU, or the CPU renderer when no GPU device is found), and
//!    the first-frame check that the drawn UI family is the theme's embedded
//!    one. `titlebar` is the height of the bar the view draws itself; pass
//!    `None` until that bar marks its drag area with `.window_drag()` and keeps
//!    clear of `Cx::chrome_insets`, and the native frame stays. `menus` are the
//!    app's commands for the macOS menu bar; other systems reach them from the
//!    window's own chords and palette.
//! 4. `tray(app: App<S>, (identity, locale), new_session: fn(&mut S, &mut Tx))
//!    -> (App<S>, TrayGuard)`: on the main thread, after [`window`] and before
//!    [`run`]; keep the returned guard alive until [`run`] returns. The tray
//!    (Windows, Linux) or menu-bar item (macOS) with Show, New session and
//!    Quit, made once the window is ready; a system with no tray logs why and
//!    the app runs without one. `show_tray(TrayStatus, Locale)` from the
//!    window's view keeps its tooltip, status line and language current.
//! 5. `run(app: App<S>, session: Session) -> Result<(), WindowError>`: in place
//!    of `App::run`. A Wayland display that fails at start is retried once over
//!    X11 in a fresh process.
//!
//! Outside the window run: `info_plist::render(identity) ->
//! String` is what `harness --info-plist` (`info_plist::FLAG`) prints for
//! the macOS bundle, and [`before_command`] is what a headless subcommand
//! (`harness login`, `harness run`) installs instead of [`before_window`]: the
//! log and the TLS provider, no display, no single instance. The identity is
//! always `systemprompt_harness_brand::identity()` (the `channel-canary` and
//! `channel-dev` features pick the channel).

pub mod appearance;
mod cursor;
mod display;
pub mod file_drop;
pub mod folder_picker;
mod fonts;
pub mod full_screen;
mod fx;
mod icon;
pub mod info_plist;
pub mod keep_awake;
pub mod keep_running;
mod logging;
pub mod pdf;
mod render;
pub mod save_dialog;
pub mod thumbs;
#[cfg(test)]
mod thumbs_tests;
mod tls;
mod tray;
pub mod webview;
pub mod window_frame;

#[cfg(target_os = "linux")]
mod desktop_entry;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
use linux as os;
#[cfg(target_os = "macos")]
use macos as os;
#[cfg(target_os = "windows")]
use windows as os;

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
compile_error!("the desktop host has no platform module for this operating system");

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::owned_thread::OwnedThread;

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::UiTheme;
use systemprompt_ui_views::components::theme::rune::{self, App, Cx, MenuItem, Tx};

pub use display::Relaunch;
pub use tray::{Tray, TrayGuard, TrayStatus, show as show_tray};

// Why: What names this build to the operating system: the brand crate's
// identity, one table for every (brand, channel) build. The window's app id
// (Wayland `app_id`, X11 `WM_CLASS`, the Windows AppUserModelID the
// installer registers, the macOS bundle identifier), the name the tray and
// the log show, and the link scheme the installer registers all come from it.
pub use systemprompt_harness_brand::Identity;

/// What [`before_window`] decided.
#[derive(Debug)]
pub enum WindowStart {
    Primary(Session),
    AlreadyRunning,
    Relaunched(i32),
}

/// What the host holds while the window runs: its owned threads, stopped and
/// joined when this drops, then the log writer, which flushes.
#[derive(Debug)]
pub struct Session {
    threads: Vec<OwnedThread>,
    _log: Option<logging::Guard>,
}

impl Session {
    pub fn keep(&mut self, thread: OwnedThread) {
        self.threads.push(thread);
    }
}

pub fn is_window_run(rune_args: &[String]) -> bool {
    !rune::tooling::Args::parse_from(rune_args.to_vec()).headless()
}

pub fn before_window(identity: &'static Identity, own_root: Option<&Path>) -> WindowStart {
    if let Some(code) = display::choose() {
        return WindowStart::Relaunched(code);
    }
    let log = logging::init(identity, own_root.map(|root| root.join("logs")));
    tls::install_crypto_provider();
    display::report();
    cursor::report();
    rune::set_app_id(identity.app_id());
    icon::install();
    // Why: only a launch argument on the build's own scheme is a link, so a
    // second launch hands its link to the first and a flag's URL value is
    // never taken for one.
    rune::url_schemes([identity.scheme()]);
    // Why: a copy on its own data root (`--data-root`) shares nothing with
    // the installed app, so it runs beside it and claims nothing.
    if own_root.is_none() && !rune::single_instance(identity.app_id()) {
        tracing::info!("another process of the app took this launch");
        return WindowStart::AlreadyRunning;
    }
    // Why: after the claim, so a launch that hands its link to the running
    // app exits at once instead of waiting on the desktop entry's writes.
    let entry = os::before_window(identity);
    WindowStart::Primary(Session {
        threads: entry.into_iter().collect(),
        _log: log,
    })
}

// Why: where the log file is written, as `before_window` places it, so a
// start that fails can name it.
#[must_use]
pub fn log_folder(identity: &'static Identity, own_root: Option<&Path>) -> Option<PathBuf> {
    own_root
        .map(|root| root.join("logs"))
        .or_else(|| os::log_dir(identity))
}

// Why: a failure of the event loop itself leaves no way to draw a Rune
// window (an event loop is made once per process), so Windows, where a
// windowed program has no console, shows the system's message box; other
// systems leave it to standard error and the log.
pub fn native_failure(title: &str, text: &str) {
    os::native_failure(title, text);
}

// Why: a headless command shares the window's log and TLS provider but
// claims no single instance, so it runs beside an open window.
pub fn before_command(identity: &'static Identity) -> Session {
    let log = logging::init(identity, None);
    tls::install_crypto_provider();
    Session {
        threads: Vec::new(),
        _log: log,
    }
}

pub fn window<S: 'static>(
    app: App<S>,
    theme: &'static UiTheme,
    titlebar: Option<f32>,
    menus: Vec<MenuItem<S>>,
) -> App<S> {
    let app = render::choose(app)
        .on_focus(focus_changed::<S>)
        .compositor(fx::Effects::default());
    let app = os::menus(os::window(app, titlebar), menus);
    fonts::check_on_first_frame(app, theme)
}

// Why: whether a system material lies under the window, so the view clears
// to transparent over it (`NATIVE_MATERIAL` on macOS, drawn under the
// frame's root).
pub fn material_live<S: 'static>(cx: &Cx<S>) -> bool {
    os::material_live(cx)
}

pub const NATIVE_MATERIAL: bool = cfg!(target_os = "macos");

#[cfg(target_os = "macos")]
pub fn glass() -> bool {
    os::glass()
}

#[cfg(not(target_os = "macos"))]
pub const fn glass() -> bool {
    false
}

// Why: Windows draws a window's material only while it is the foreground
// window and its own flat fallback otherwise; the view follows with the
// opaque ground, so it needs to know (native bar N5).
static FOCUSED: AtomicBool = AtomicBool::new(true);

fn focus_changed<S>(_: &mut S, focused: bool, _: &mut Tx) {
    FOCUSED.store(focused, Ordering::Relaxed);
}

pub fn window_focused() -> bool {
    FOCUSED.load(Ordering::Relaxed)
}

pub fn tray<S: 'static>(
    app: App<S>,
    (identity, locale): (&'static Identity, Locale),
    new_session: fn(&mut S, &mut Tx),
) -> (App<S>, TrayGuard) {
    tray::install(app, (identity, locale), new_session)
}

/// Why the window's event loop did not run, in Rune's words.
#[derive(Debug, thiserror::Error)]
pub enum WindowError {
    #[error("{0}")]
    Rune(String),
    #[error("{message}; over X11 the app exited with {code}")]
    Relaunched { message: String, code: i32 },
}

pub fn run<S: 'static>(app: App<S>, session: Session) -> Result<(), WindowError> {
    let result = app.try_run();
    // Why: a relaunch over X11 claims the single instance itself, so this
    // process lets go of it first.
    rune::release_instance();
    let result = match result {
        Err(error) => match display::after_failure(&error) {
            Relaunch::Done(0) => Ok(()),
            Relaunch::Done(code) => Err(WindowError::Relaunched {
                message: error,
                code,
            }),
            Relaunch::NotTried => Err(WindowError::Rune(error)),
        },
        Ok(()) => Ok(()),
    };
    // Why: the log writer is in `session`; a failure logged after it drops
    // never reaches the file, and a Finder launch has no standard error.
    if let Err(error) = &result {
        tracing::error!(%error, "the window's event loop failed");
    }
    drop(session);
    result
}
