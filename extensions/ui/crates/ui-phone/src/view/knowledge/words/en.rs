//! The knowledge pages' words in English.

use super::PhoneKnowledgeWords;

#[must_use]
pub(super) const fn text(key: PhoneKnowledgeWords) -> &'static str {
    match key {
        PhoneKnowledgeWords::Title => "Knowledge base",
        PhoneKnowledgeWords::Spaces => "Spaces",
        PhoneKnowledgeWords::Loading => "Loading the knowledge base",
        PhoneKnowledgeWords::NoSpaces => "No spaces you can read.",
        PhoneKnowledgeWords::Empty => "No documents here.",
        PhoneKnowledgeWords::Failed => "Could not read the knowledge base.",
        PhoneKnowledgeWords::NotHere => "Not available here",
        PhoneKnowledgeWords::Retry => "Retry",
        PhoneKnowledgeWords::Up => "Back to {{place}}",
        PhoneKnowledgeWords::SpaceKind => "Space",
        PhoneKnowledgeWords::DocumentKind => "Document",
        PhoneKnowledgeWords::HasPages => "Document with pages",
        PhoneKnowledgeWords::ReadThis => "Read {{title}}",
        PhoneKnowledgeWords::Search => "Search or ask",
        PhoneKnowledgeWords::Searching => "Searching",
        PhoneKnowledgeWords::SearchFailed => "The search failed.",
        PhoneKnowledgeWords::NoHits => "Nothing matches {{query}}.",
        PhoneKnowledgeWords::TextOnly => "Searched on text alone.",
        PhoneKnowledgeWords::Results => "Results",
        PhoneKnowledgeWords::Answer => "Answer",
        PhoneKnowledgeWords::Asking => "Finding an answer",
        PhoneKnowledgeWords::NotFound => "No answer in the documents you can read.",
        PhoneKnowledgeWords::AnswerFailed => "Could not answer.",
        PhoneKnowledgeWords::Source => "Source {{number}}: {{title}}",
        PhoneKnowledgeWords::Opening => "Opening the document",
        PhoneKnowledgeWords::OpenFailed => "Could not open the document.",
        PhoneKnowledgeWords::BodyEmpty => "This document is empty.",
        PhoneKnowledgeWords::Language => "Language",
        PhoneKnowledgeWords::NewPage => "New page",
        PhoneKnowledgeWords::PageTitle => "Title",
        PhoneKnowledgeWords::NeedTitle => "Give the page a title.",
        PhoneKnowledgeWords::Create => "Add page",
        PhoneKnowledgeWords::EditPage => "Edit",
        PhoneKnowledgeWords::Body => "Text (Markdown)",
        PhoneKnowledgeWords::Save => "Save",
        PhoneKnowledgeWords::Bin => "Move to bin",
        PhoneKnowledgeWords::BinAsk => "Move this page to the bin?",
        PhoneKnowledgeWords::BinBody => {
            "It leaves the knowledge base with the pages under it. Someone who manages the space can restore it."
        },
        PhoneKnowledgeWords::Cancel => "Cancel",
        PhoneKnowledgeWords::Actions => "Page actions",
    }
}
