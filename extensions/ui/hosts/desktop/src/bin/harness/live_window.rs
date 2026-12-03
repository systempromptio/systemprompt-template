//! The live app's window run: the platform layer around the live app.

use systemprompt_ui_desktop::live::launch as live_app;
use systemprompt_ui_desktop::live::paths::LivePaths;
use systemprompt_ui_desktop::live::prefs::{FIRST_SIZE, Prefs};
use systemprompt_ui_desktop::live::update::close::{close_request, quit_request};
use systemprompt_ui_desktop::live::view::title_bar;
use systemprompt_ui_desktop::platform;
use systemprompt_ui_views::components::theme::UiTheme;

use crate::start_failure::StartFailure;

// Why: the platform layer wraps the live app: the display server, the log,
// the TLS provider and the single instance before anything starts, the
// native window and renderer, the tray, and the run with its X11 retry.
#[expect(
    clippy::exit,
    reason = "the X11 relaunch already ran the app; this process exits with its code"
)]
pub(crate) fn live(
    theme: &'static UiTheme,
    rune: Vec<String>,
    data_root: Option<std::path::PathBuf>,
    drive: Option<&std::path::Path>,
) -> Result<(), StartFailure> {
    let identity = systemprompt_harness_brand::identity();
    let mut session = match platform::before_window(identity, data_root.as_deref()) {
        platform::WindowStart::Relaunched(code) => std::process::exit(code),
        platform::WindowStart::AlreadyRunning => return Ok(()),
        platform::WindowStart::Primary(session) => session,
    };
    let (request, rune) = live_app::launch_request(identity.scheme(), rune);
    // Why: a copy on its own data root is a second process of the app, so
    // it adds no second tray item beside the installed one's.
    let own_root = data_root.is_some();
    let frames_root = data_root.clone().unwrap_or_else(|| identity.data_root());
    // Why: the log writer lives in `session`, which a failed start drops
    // before `main` explains the failure, so the cause is logged here first.
    let (app, stopper) = live_app::open(theme, rune, &request, data_root, drive.is_some())
        .inspect_err(|error| tracing::error!(%error, "the live app's data could not be opened"))
        .map_err(StartFailure::Data)?;
    if let Some(dir) = drive {
        session.keep(
            systemprompt_ui_desktop::live::drive::start(dir, app.handle())
                .inspect_err(|error| tracing::error!(%error, "the test driver could not start"))
                .map_err(StartFailure::Driver)?,
        );
    }
    let home = dirs::home_dir().unwrap_or_else(|| identity.data_root());
    let paths = LivePaths::under(frames_root, home);
    let prefs = Prefs::load(&paths.window_file());
    let menus = systemprompt_ui_desktop::live::menubar::native_items(prefs.locale());
    let app = platform::window(app, theme, title_bar(theme), menus);
    let frames_file = paths.state.join(platform::window_frame::Frames::FILE);
    let app = platform::window_frame::remember(app, frames_file, FIRST_SIZE, &mut session);
    // Why: with the tray a close keeps the app running and a quit asks the
    // update first; a copy on its own root has no tray to come back from.
    let app = if own_root {
        app
    } else {
        platform::keep_running::keep_running(app, close_request, quit_request)
    };
    let (app, tray) = if own_root {
        (app, None)
    } else {
        let (app, guard) = platform::tray(app, (identity, prefs.locale()), live_app::new_session);
        (app, Some(guard))
    };
    let ran = platform::run(app, session);
    drop(tray);
    stopper.stop();
    ran.map_err(StartFailure::Window)
}
