//! The editor's words in French.

use super::EditorWords;

#[must_use]
pub(super) const fn text(key: EditorWords) -> &'static str {
    match key {
        EditorWords::Document => "Document",
        EditorWords::Cell => "Cellule {{column}} de la ligne {{row}}",
        EditorWords::Divider => "Séparateur",
        EditorWords::PageBreak => "Saut de page",
        EditorWords::Image => "Image",
        EditorWords::ImageAlt => "Image : {{alt}}",
        EditorWords::Opaque => "{{label}} : ce bloc ne peut pas être modifié ici",
        EditorWords::Todo => "À faire",
        EditorWords::Done => "Fait",
        EditorWords::Empty => "Commencez à écrire, ou tapez # et une espace pour un titre",
    }
}
