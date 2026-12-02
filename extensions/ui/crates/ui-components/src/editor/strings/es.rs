//! The editor's words in Spanish.

use super::EditorWords;

#[must_use]
pub(super) const fn text(key: EditorWords) -> &'static str {
    match key {
        EditorWords::Document => "Documento",
        EditorWords::Cell => "Celda {{column}} de la fila {{row}}",
        EditorWords::Divider => "Separador",
        EditorWords::PageBreak => "Salto de página",
        EditorWords::Image => "Imagen",
        EditorWords::ImageAlt => "Imagen: {{alt}}",
        EditorWords::Opaque => "{{label}}: este bloque no se puede editar aquí",
        EditorWords::Todo => "Pendiente",
        EditorWords::Done => "Hecho",
        EditorWords::Empty => "Empieza a escribir, o escribe # y un espacio para un título",
    }
}
