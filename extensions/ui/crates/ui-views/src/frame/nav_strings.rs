//! The command table's names for moving about the window and the app's own
//! commands: back and forward, stepping through the sessions, searching
//! them, reopening a closed tab, full screen, About, the log folder,
//! Quit, the zoom and the app menu's name.

pub(crate) const CMD_GO_BACK: &str = "Go back";
pub(crate) const CMD_GO_FORWARD: &str = "Go forward";
pub(crate) const CMD_PREVIOUS_SESSION: &str = "Previous session";
pub(crate) const CMD_NEXT_SESSION: &str = "Next session";
pub(crate) const CMD_PREVIOUS_UNSEEN: &str = "Previous session with activity";
pub(crate) const CMD_NEXT_UNSEEN: &str = "Next session with activity";
pub(crate) const CMD_SEARCH_SESSIONS: &str = "Search sessions";
pub(crate) const CMD_REOPEN_TAB: &str = "Reopen closed tab";
pub(crate) const CMD_FULL_SCREEN: &str = "Toggle full screen";
pub(crate) const CMD_ABOUT: &str = "About";
pub(crate) const CMD_LOGS: &str = "Show log folder";
pub(crate) const CMD_QUIT: &str = "Quit";
pub(crate) const APP_MENU: &str = "Menu";
pub(crate) const CMD_ZOOM_IN: &str = "Zoom in";
pub(crate) const CMD_ZOOM_OUT: &str = "Zoom out";
pub(crate) const CMD_ZOOM_RESET: &str = "Actual size";
pub(crate) const CMD_SELECT_LAYER: &str = "Show the focused tab";
