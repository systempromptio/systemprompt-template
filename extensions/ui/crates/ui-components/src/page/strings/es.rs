//! The page scaffold's words in Spanish.

use super::PageWords;

#[must_use]
pub(super) const fn text(key: PageWords) -> &'static str {
    match key {
        PageWords::Loading => "Cargando",
        PageWords::Actions => "Acciones de la página",
        PageWords::Toolbar => "Barra de herramientas",
        PageWords::List => "Lista",
        PageWords::Detail => "Detalle",
        PageWords::FailedNext => "Vuelve a intentarlo cuando vuelva la conexión.",
        PageWords::Refused => "No permitido",
        PageWords::RefusedNext => "Pide acceso a un administrador.",
    }
}
