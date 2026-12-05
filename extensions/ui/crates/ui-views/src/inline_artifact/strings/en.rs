//! An inline artifact's words in English.

use super::InlineWords;

#[must_use]
pub(super) const fn text(key: InlineWords) -> &'static str {
    match key {
        InlineWords::Region => "Artifact in the conversation",
        InlineWords::FilterHint => "Filter rows",
        InlineWords::SortedBy => "Sorted by {{column}}, {{order}}",
        InlineWords::Yes => "Yes",
        InlineWords::No => "No",
        InlineWords::Done => "done",
        InlineWords::NotDone => "not done",
        InlineWords::CellHint => "Press to edit",
        InlineWords::NewItem => "New item",
        InlineWords::Actions => "Actions",
        InlineWords::ItemField => "Item",
        InlineWords::MarkdownField => "Markdown",
    }
}
