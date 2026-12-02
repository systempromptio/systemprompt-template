//! The editor's words in English.

use super::EditorWords;

#[must_use]
pub(super) const fn text(key: EditorWords) -> &'static str {
    match key {
        EditorWords::Document => "Document",
        EditorWords::Cell => "Table cell {{column}} of row {{row}}",
        EditorWords::Divider => "Divider",
        EditorWords::PageBreak => "Page break",
        EditorWords::Image => "Image",
        EditorWords::ImageAlt => "Image: {{alt}}",
        EditorWords::Opaque => "{{label}}: this block cannot be edited here",
        EditorWords::Todo => "To do",
        EditorWords::Done => "Done",
        EditorWords::Empty => "Start writing, or type # and a space for a heading",
    }
}
