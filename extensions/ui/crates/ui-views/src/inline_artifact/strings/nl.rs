//! An inline artifact's words in Dutch.

use super::InlineWords;

#[must_use]
pub(super) const fn text(key: InlineWords) -> &'static str {
    match key {
        InlineWords::Region => "Artefact in het gesprek",
        InlineWords::FilterHint => "Rijen filteren",
        InlineWords::SortedBy => "Gesorteerd op {{column}}, {{order}}",
        InlineWords::Yes => "Ja",
        InlineWords::No => "Nee",
        InlineWords::Done => "klaar",
        InlineWords::NotDone => "niet klaar",
        InlineWords::CellHint => "Druk om te bewerken",
        InlineWords::NewItem => "Nieuw item",
        InlineWords::Actions => "Acties",
        InlineWords::ItemField => "Item",
        InlineWords::MarkdownField => "Markdown",
    }
}
