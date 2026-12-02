//! The window's and the app's own command names in Dutch.

use super::NavWords;

#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: NavWords) -> &'static str {
    match key {
        NavWords::CmdGoBack => "Teruggaan",
        NavWords::CmdGoForward => "Vooruitgaan",
        NavWords::CmdPreviousSession => "Vorige sessie",
        NavWords::CmdNextSession => "Volgende sessie",
        NavWords::CmdPreviousUnseen => "Vorige sessie met activiteit",
        NavWords::CmdNextUnseen => "Volgende sessie met activiteit",
        NavWords::CmdSearchSessions => "Sessies zoeken",
        NavWords::CmdReopenTab => "Gesloten tabblad heropenen",
        NavWords::CmdFullScreen => "Volledig scherm aan of uit",
        NavWords::CmdAbout => "Over",
        NavWords::CmdLogs => "Logmap tonen",
        NavWords::CmdQuit => "Afsluiten",
        NavWords::AppMenu => "Menu",
        NavWords::CmdZoomIn => "Inzoomen",
        NavWords::CmdZoomOut => "Uitzoomen",
        NavWords::CmdZoomReset => "Werkelijke grootte",
        NavWords::CmdSelectLayer => "Het geselecteerde tabblad tonen",
        NavWords::LeadZone => "Venster",
        NavWords::CentreZone => "Pagina",
        NavWords::TrailZone => "Werkpaneel",
        NavWords::PageLayers => "Paginasecties",
        NavWords::PaneLayers => "Weergaven van het werkpaneel",
        NavWords::MenuApp => "App",
        NavWords::MenuFile => "Bestand",
        NavWords::MenuView => "Weergave",
        NavWords::MenuGo => "Ga",
        NavWords::MenuWindow => "Venster",
        NavWords::MenuHelp => "Help",
        NavWords::About => "Over",
        NavWords::CheckForUpdates => "Controleren op updates",
        NavWords::ExportLogs => "Logs exporteren",
        NavWords::Quit => "Afsluiten",
        NavWords::NewSession => "Nieuwe sessie",
        NavWords::CloseTab => "Tabblad sluiten",
        NavWords::CommandPalette => "Opdrachtenpalet",
        NavWords::ToggleSidebar => "Zijbalk",
        NavWords::TogglePane => "Werkpaneel",
        NavWords::ZoomIn => "Inzoomen",
        NavWords::ZoomOut => "Uitzoomen",
        NavWords::ActualSize => "Werkelijke grootte",
        NavWords::FullScreen => "Volledig scherm",
        NavWords::Back => "Terug",
        NavWords::Forward => "Vooruit",
        NavWords::PreviousSession => "Vorige sessie",
        NavWords::NextSession => "Volgende sessie",
        NavWords::Home => "Start",
        NavWords::SearchSessions => "Sessies zoeken",
        NavWords::SwitchProject => "Ander project",
        NavWords::NextTab => "Volgend tabblad",
        NavWords::PreviousTab => "Vorig tabblad",
        NavWords::ReopenClosedTab => "Gesloten tabblad heropenen",
    }
}
