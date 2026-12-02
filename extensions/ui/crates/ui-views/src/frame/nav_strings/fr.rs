//! The window's and the app's own command names in French.

use super::NavWords;

#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: NavWords) -> &'static str {
    match key {
        NavWords::CmdGoBack => "Revenir en arrière",
        NavWords::CmdGoForward => "Aller en avant",
        NavWords::CmdPreviousSession => "Session précédente",
        NavWords::CmdNextSession => "Session suivante",
        NavWords::CmdPreviousUnseen => "Session précédente avec activité",
        NavWords::CmdNextUnseen => "Session suivante avec activité",
        NavWords::CmdSearchSessions => "Rechercher des sessions",
        NavWords::CmdReopenTab => "Rouvrir l'onglet fermé",
        NavWords::CmdFullScreen => "Activer ou quitter le plein écran",
        NavWords::CmdAbout => "À propos",
        NavWords::CmdLogs => "Afficher le dossier des journaux",
        NavWords::CmdQuit => "Quitter",
        NavWords::AppMenu => "Menu",
        NavWords::CmdZoomIn => "Zoom avant",
        NavWords::CmdZoomOut => "Zoom arrière",
        NavWords::CmdZoomReset => "Taille réelle",
        NavWords::CmdSelectLayer => "Afficher l'onglet sélectionné",
        NavWords::LeadZone => "Fenêtre",
        NavWords::CentreZone => "Page",
        NavWords::TrailZone => "Volet de travail",
        NavWords::PageLayers => "Sections de la page",
        NavWords::PaneLayers => "Vues du volet de travail",
        NavWords::MenuApp => "Application",
        NavWords::MenuFile => "Fichier",
        NavWords::MenuView => "Affichage",
        NavWords::MenuGo => "Aller",
        NavWords::MenuWindow => "Fenêtre",
        NavWords::MenuHelp => "Aide",
        NavWords::About => "À propos",
        NavWords::CheckForUpdates => "Rechercher des mises à jour",
        NavWords::ExportLogs => "Exporter les journaux",
        NavWords::Quit => "Quitter",
        NavWords::NewSession => "Nouvelle session",
        NavWords::CloseTab => "Fermer l'onglet",
        NavWords::CommandPalette => "Palette de commandes",
        NavWords::ToggleSidebar => "Barre latérale",
        NavWords::TogglePane => "Volet de travail",
        NavWords::ZoomIn => "Zoom avant",
        NavWords::ZoomOut => "Zoom arrière",
        NavWords::ActualSize => "Taille réelle",
        NavWords::FullScreen => "Plein écran",
        NavWords::Back => "Retour",
        NavWords::Forward => "Suivant",
        NavWords::PreviousSession => "Session précédente",
        NavWords::NextSession => "Session suivante",
        NavWords::Home => "Accueil",
        NavWords::SearchSessions => "Rechercher des sessions",
        NavWords::SwitchProject => "Changer de projet",
        NavWords::NextTab => "Onglet suivant",
        NavWords::PreviousTab => "Onglet précédent",
        NavWords::ReopenClosedTab => "Rouvrir l'onglet fermé",
    }
}
