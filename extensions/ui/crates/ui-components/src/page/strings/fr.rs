//! The page scaffold's words in French.

use super::PageWords;

#[must_use]
pub(super) const fn text(key: PageWords) -> &'static str {
    match key {
        PageWords::Loading => "Chargement",
        PageWords::Actions => "Actions de la page",
        PageWords::Toolbar => "Barre d’outils",
        PageWords::List => "Liste",
        PageWords::Detail => "Détail",
        PageWords::FailedNext => "Réessayez quand la connexion sera rétablie.",
        PageWords::Refused => "Non autorisé",
        PageWords::RefusedNext => "Demandez l’accès à un administrateur.",
    }
}
