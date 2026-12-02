//! The window's and the app's own command names in Spanish.

use super::NavWords;

#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: NavWords) -> &'static str {
    match key {
        NavWords::CmdGoBack => "Atrás",
        NavWords::CmdGoForward => "Adelante",
        NavWords::CmdPreviousSession => "Sesión anterior",
        NavWords::CmdNextSession => "Siguiente sesión",
        NavWords::CmdPreviousUnseen => "Sesión anterior con actividad",
        NavWords::CmdNextUnseen => "Siguiente sesión con actividad",
        NavWords::CmdSearchSessions => "Buscar sesiones",
        NavWords::CmdReopenTab => "Reabrir la pestaña cerrada",
        NavWords::CmdFullScreen => "Activar o desactivar la pantalla completa",
        NavWords::CmdAbout => "Acerca de",
        NavWords::CmdLogs => "Mostrar la carpeta de registros",
        NavWords::CmdQuit => "Salir",
        NavWords::AppMenu => "Menú",
        NavWords::CmdZoomIn => "Ampliar",
        NavWords::CmdZoomOut => "Reducir",
        NavWords::CmdZoomReset => "Tamaño real",
        NavWords::CmdSelectLayer => "Mostrar la pestaña seleccionada",
        NavWords::LeadZone => "Ventana",
        NavWords::CentreZone => "Página",
        NavWords::TrailZone => "Panel de trabajo",
        NavWords::PageLayers => "Secciones de la página",
        NavWords::PaneLayers => "Vistas del panel de trabajo",
        NavWords::MenuApp => "Aplicación",
        NavWords::MenuFile => "Archivo",
        NavWords::MenuView => "Ver",
        NavWords::MenuGo => "Ir",
        NavWords::MenuWindow => "Ventana",
        NavWords::MenuHelp => "Ayuda",
        NavWords::About => "Acerca de",
        NavWords::CheckForUpdates => "Buscar actualizaciones",
        NavWords::ExportLogs => "Exportar registros",
        NavWords::Quit => "Salir",
        NavWords::NewSession => "Nueva sesión",
        NavWords::CloseTab => "Cerrar pestaña",
        NavWords::CommandPalette => "Paleta de comandos",
        NavWords::ToggleSidebar => "Barra lateral",
        NavWords::TogglePane => "Panel de trabajo",
        NavWords::ZoomIn => "Ampliar",
        NavWords::ZoomOut => "Reducir",
        NavWords::ActualSize => "Tamaño real",
        NavWords::FullScreen => "Pantalla completa",
        NavWords::Back => "Atrás",
        NavWords::Forward => "Adelante",
        NavWords::PreviousSession => "Sesión anterior",
        NavWords::NextSession => "Siguiente sesión",
        NavWords::Home => "Inicio",
        NavWords::SearchSessions => "Buscar sesiones",
        NavWords::SwitchProject => "Cambiar de proyecto",
        NavWords::NextTab => "Pestaña siguiente",
        NavWords::PreviousTab => "Pestaña anterior",
        NavWords::ReopenClosedTab => "Reabrir la pestaña cerrada",
    }
}
