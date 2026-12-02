//! The names for moving about the window and the app's own commands, the
//! menu bar's menus and items, and the header row's zones and layer tabs,
//! one table per language.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A name of a window or app command, menu or zone.
    pub(crate) enum NavWords {
        CmdGoBack,
        CmdGoForward,
        CmdPreviousSession,
        CmdNextSession,
        CmdPreviousUnseen,
        CmdNextUnseen,
        CmdSearchSessions,
        CmdReopenTab,
        CmdFullScreen,
        CmdAbout,
        CmdLogs,
        CmdQuit,
        AppMenu,
        CmdZoomIn,
        CmdZoomOut,
        CmdZoomReset,
        CmdSelectLayer,
        LeadZone,
        CentreZone,
        TrailZone,
        PageLayers,
        PaneLayers,
        MenuApp,
        MenuFile,
        MenuView,
        MenuGo,
        MenuWindow,
        MenuHelp,
        About,
        CheckForUpdates,
        ExportLogs,
        Quit,
        NewSession,
        CloseTab,
        CommandPalette,
        ToggleSidebar,
        TogglePane,
        ZoomIn,
        ZoomOut,
        ActualSize,
        FullScreen,
        Back,
        Forward,
        PreviousSession,
        NextSession,
        Home,
        SearchSessions,
        SwitchProject,
        NextTab,
        PreviousTab,
        ReopenClosedTab,
    }
}

impl Catalogue for NavWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

#[must_use]
pub(crate) const fn english(key: NavWords) -> &'static str {
    en::text(key)
}

#[cfg(test)]
mod tests {
    use super::NavWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<NavWords>();
    }
}
