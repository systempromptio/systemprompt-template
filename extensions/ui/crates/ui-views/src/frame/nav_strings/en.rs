//! The window's and the app's own command names in English.

use super::NavWords;

#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: NavWords) -> &'static str {
    match key {
        NavWords::CmdGoBack => "Go back",
        NavWords::CmdGoForward => "Go forward",
        NavWords::CmdPreviousSession => "Previous session",
        NavWords::CmdNextSession => "Next session",
        NavWords::CmdPreviousUnseen => "Previous session with activity",
        NavWords::CmdNextUnseen => "Next session with activity",
        NavWords::CmdSearchSessions => "Search sessions",
        NavWords::CmdReopenTab => "Reopen closed tab",
        NavWords::CmdFullScreen => "Toggle full screen",
        NavWords::CmdAbout => "About",
        NavWords::CmdLogs => "Show log folder",
        NavWords::CmdQuit => "Quit",
        NavWords::AppMenu => "Menu",
        NavWords::CmdZoomIn => "Zoom in",
        NavWords::CmdZoomOut => "Zoom out",
        NavWords::CmdZoomReset => "Actual size",
        NavWords::CmdSelectLayer => "Show the focused tab",
        NavWords::LeadZone => "Window",
        NavWords::CentreZone => "Page",
        NavWords::TrailZone => "Working pane",
        NavWords::PageLayers => "Page sections",
        NavWords::PaneLayers => "Working pane views",
        NavWords::MenuApp => "App",
        NavWords::MenuFile => "File",
        NavWords::MenuView => "View",
        NavWords::MenuGo => "Go",
        NavWords::MenuWindow => "Window",
        NavWords::MenuHelp => "Help",
        NavWords::About => "About",
        NavWords::CheckForUpdates => "Check for updates",
        NavWords::ExportLogs => "Export logs",
        NavWords::Quit => "Quit",
        NavWords::NewSession => "New session",
        NavWords::CloseTab => "Close tab",
        NavWords::CommandPalette => "Command palette",
        NavWords::ToggleSidebar => "Sidebar",
        NavWords::TogglePane => "Working pane",
        NavWords::ZoomIn => "Zoom in",
        NavWords::ZoomOut => "Zoom out",
        NavWords::ActualSize => "Actual size",
        NavWords::FullScreen => "Full screen",
        NavWords::Back => "Back",
        NavWords::Forward => "Forward",
        NavWords::PreviousSession => "Previous session",
        NavWords::NextSession => "Next session",
        NavWords::Home => "Home",
        NavWords::SearchSessions => "Search sessions",
        NavWords::SwitchProject => "Switch project",
        NavWords::NextTab => "Next tab",
        NavWords::PreviousTab => "Previous tab",
        NavWords::ReopenClosedTab => "Reopen closed tab",
    }
}
