//! Keep running when closed.
//!
//! The window's close goes through the app's close hook, and the app and its
//! event loop stay after the window goes, until a quit; the tray's Show reopens
//! it. A quit goes through the app's quit hook, so an install put off until the
//! quit can run first.

use systemprompt_ui_views::components::theme::rune::{App, CloseResponse, QuitResponse, Tx};

#[must_use]
pub fn keep_running<S: 'static>(
    app: App<S>,
    close: fn(&mut S, &mut Tx) -> CloseResponse,
    quit: fn(&mut S, &mut Tx) -> QuitResponse,
) -> App<S> {
    app.keep_running()
        .on_close_request(close)
        .on_quit_request(quit)
}
