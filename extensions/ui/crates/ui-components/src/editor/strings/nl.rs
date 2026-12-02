//! The editor's words in Dutch.

use super::EditorWords;

#[must_use]
pub(super) const fn text(key: EditorWords) -> &'static str {
    match key {
        EditorWords::Document => "Document",
        EditorWords::Cell => "Cel {{column}} van rij {{row}}",
        EditorWords::Divider => "Scheidingslijn",
        EditorWords::PageBreak => "Pagina-einde",
        EditorWords::Image => "Afbeelding",
        EditorWords::ImageAlt => "Afbeelding: {{alt}}",
        EditorWords::Opaque => "{{label}}: dit blok kan hier niet worden bewerkt",
        EditorWords::Todo => "Te doen",
        EditorWords::Done => "Klaar",
        EditorWords::Empty => "Begin met schrijven, of typ # en een spatie voor een kop",
    }
}
