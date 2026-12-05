//! An inline artifact's words in Spanish.

use super::InlineWords;

#[must_use]
pub(super) const fn text(key: InlineWords) -> &'static str {
    match key {
        InlineWords::Region => "Artefacto en la conversación",
        InlineWords::FilterHint => "Filtrar filas",
        InlineWords::SortedBy => "Ordenado por {{column}}, {{order}}",
        InlineWords::Yes => "Sí",
        InlineWords::No => "No",
        InlineWords::Done => "hecho",
        InlineWords::NotDone => "sin hacer",
        InlineWords::CellHint => "Pulsa para editar",
        InlineWords::NewItem => "Elemento nuevo",
        InlineWords::Actions => "Acciones",
        InlineWords::ItemField => "Elemento",
        InlineWords::MarkdownField => "Markdown",
    }
}
