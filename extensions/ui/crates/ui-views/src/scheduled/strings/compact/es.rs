//! The Scheduled list's Compact words in Spanish.

use super::CompactWords;

#[must_use]
pub(super) const fn text(key: CompactWords) -> &'static str {
    match key {
        CompactWords::TabMine => "Mis programaciones",
        CompactWords::NewTask => "Nueva programación",
        CompactWords::Search => "Buscar programaciones",
        CompactWords::Loading => "Cargando programaciones…",
        CompactWords::Empty => {
            "Aún no hay programaciones. Aquí aparecen las de tu ordenador y las de la nube."
        },
        CompactWords::NoMatch => "Ninguna programación coincide con estos filtros.",
        CompactWords::Offline => {
            "Sin conexión. Estas son las programaciones de la última sincronización."
        },
        CompactWords::FailedTitle => "No se pudieron cargar las programaciones.",
        CompactWords::RefusedTitle => "Las programaciones no están disponibles para ti.",
    }
}
