//! The in-app menu bar on Windows and Linux, drawn from the one menu bar
//! model: the window carries it as the app menu's cascade, in the header
//! row's lead zone. The open menu's key (`file`, `view`, ...) is the
//! host's, reached through a lens.

use super::menubar::MenuBarModel;

/// How the bar reaches the open menu's key in the host's state.
pub type MenuBarAccess<S> = fn(&mut S) -> &mut Option<String>;

/// The menu bar as the window carries it: its menus cascading from the app
/// menu in the header row's lead zone. `open` is the open menu's key,
/// reached through `access`.
#[derive(Debug)]
pub struct WindowMenuBar<S> {
    pub model: MenuBarModel,
    pub open: Option<String>,
    pub access: MenuBarAccess<S>,
}
