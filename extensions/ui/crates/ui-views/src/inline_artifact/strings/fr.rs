//! An inline artifact's words in French.

use super::InlineWords;

#[must_use]
pub(super) const fn text(key: InlineWords) -> &'static str {
    match key {
        InlineWords::Region => "Artefact dans la conversation",
        InlineWords::FilterHint => "Filtrer les lignes",
        InlineWords::SortedBy => "Trié par {{column}}, {{order}}",
        InlineWords::Yes => "Oui",
        InlineWords::No => "Non",
        InlineWords::Done => "fait",
        InlineWords::NotDone => "à faire",
        InlineWords::CellHint => "Appuyez pour modifier",
        InlineWords::NewItem => "Nouvel élément",
        InlineWords::Actions => "Actions",
        InlineWords::ItemField => "Élément",
        InlineWords::MarkdownField => "Markdown",
    }
}
