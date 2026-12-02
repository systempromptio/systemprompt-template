//! The live app's window run: the platform layer around the live app.

use systemprompt_ui_desktop::live::launch as live_app;
use systemprompt_ui_desktop::live::view::title_bar;
use systemprompt_ui_desktop::platform;
use systemprompt_ui_views::components::theme::UiTheme;

use crate::start_failure::StartFailure;

// Why: the platform layer wraps the live app: the display server, the log,
// the TLS provider and the single instance before anything starts, the
// native window and renderer, the tray, and the run with its X11 retry.
#[expect(
    clippy::needless_pass_by_value,
    reason = "a callback signature takes it by value"
)]
#[expect(
    clippy::exit,
    reason = "the X11 relaunch already ran the app; this process exits with its code"
)]
pub(crate) fn live(
    theme: &'static UiTheme,
    rune: Vec<String>,
    data_root: Option<std::path::PathBuf>,
    drive: Option<std::path::PathBuf>,
) -> Result<(), StartFailure> {
    let identity = systemprompt_harness_brand::identity();
    let session = match platform::before_window(identity, data_root.as_deref()) {
        platform::WindowStart::Relaunched(code) => std::process::exit(code),
        platform::WindowStart::AlreadyRunning => return Ok(()),
        platform::WindowStart::Primary(session) => session,
    };
    let (request, rune) = live_app::launch_request(identity.scheme(), rune);
    // Why: a copy on its own data root is a second process of the app, so
    // it adds no second tray item beside the installed one's.
    let own_root = data_root.is_some();
    let frames_root = data_root.clone().unwrap_or_else(|| identity.data_root());
    let (app, stopper) = live_app::open(theme, rune, &request, data_root, drive.is_some())
        .map_err(StartFailure::Data)?;
    if let Some(dir) = &drive {
        systemprompt_ui_desktop::live::drive::start(dir, app.handle())
            .map_err(|e| StartFailure::Driver(e.to_string()))?;
    }
    let menus = systemprompt_ui_desktop::live::menubar::native_items();
    let app = platform::window(app, theme, title_bar(theme), menus);
    let app = platform::window_frame::remember(app, &frames_root);
    let (app, tray) = if own_root {
        (app, None)
    } else {
        let (app, guard) = platform::tray(app, identity, live_app::new_session);
        (app, Some(guard))
    };
    let ran = platform::run(app, session);
    drop(tray);
    stopper.stop();
    ran.map_err(StartFailure::Window)
}
