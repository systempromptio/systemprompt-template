//! The Home page's words in Spanish.

use super::HomeWords;

#[must_use]
pub(super) const fn text(key: HomeWords) -> &'static str {
    match key {
        HomeWords::HomePage => "Inicio",
        HomeWords::Search => "Buscar sesiones",
        HomeWords::Projects => "Proyectos",
        HomeWords::Sessions => "Sesiones",
        HomeWords::NoProject => "Ninguna carpeta elegida",
        HomeWords::AddProject => "Abrir una carpeta",
        HomeWords::NewSession => "Nueva sesión",
        HomeWords::GoTo => "Ir a",
        HomeWords::Description => "Tu proyecto y las sesiones que has abierto en él.",
        HomeWords::Instance => "Instancia",
        HomeWords::NoSessionsTitle => "Aún no hay sesiones",
        HomeWords::NoSessionsLine => {
            "Empieza una sesión para preguntar, planificar o construir en este proyecto. Aparece aquí en cuanto empieza."
        },
    }
}
