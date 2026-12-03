//! The Brain host side's words in English.

use super::KnowledgeHostWords;

#[must_use]
pub(super) const fn text(key: KnowledgeHostWords) -> &'static str {
    match key {
        KnowledgeHostWords::Title => "Knowledge",
        KnowledgeHostWords::Console => "Console",
        KnowledgeHostWords::Downloading => "Downloading {{name}}: {{percent}}%",
        KnowledgeHostWords::DownloadingBytes => "Downloading {{name}}: {{received}} bytes",
        KnowledgeHostWords::CancelDownload => "Cancel download",
        KnowledgeHostWords::Unwritable => "The file could not be written on this computer.",
        KnowledgeHostWords::NotCreatedSpace => "The space was not created",
        KnowledgeHostWords::Access => "Access",
        KnowledgeHostWords::CloseAccess => "Close access",
        KnowledgeHostWords::AddFile => "Add a file",
        KnowledgeHostWords::Untitled => "Untitled",
        KnowledgeHostWords::NewFolder => "New folder",
        KnowledgeHostWords::NotChanged => "The knowledge base was not changed",
        KnowledgeHostWords::NotCreated => "The document was not created",
        KnowledgeHostWords::NotUploaded => "The file was not added",
        KnowledgeHostWords::NotDownloaded => "The file was not downloaded",
        KnowledgeHostWords::LastCopy => "the last copy read",
        KnowledgeHostWords::SignedOut => "No instance is signed in. Sign in, then retry.",
        KnowledgeHostWords::Offline => {
            "The instance could not be reached. Check the connection, then retry."
        },
        KnowledgeHostWords::Denied => "You do not have access to this. Ask a manager of the space.",
        KnowledgeHostWords::NotFound => {
            "This document is no longer there. The tree has been read again."
        },
        KnowledgeHostWords::Conflict => "Someone saved a newer version first.",
        KnowledgeHostWords::Invalid => {
            "The instance refused what was entered. Check the fields, then retry."
        },
        KnowledgeHostWords::InvalidMove => "A document cannot move there.",
        KnowledgeHostWords::AssetRefused => "The instance refused this file.",
        KnowledgeHostWords::TooLarge => "The file is too large for the instance.",
        KnowledgeHostWords::SearchUnavailable => "Search is unavailable on the instance right now.",
        KnowledgeHostWords::AnswerUnavailable => {
            "Answers are unavailable on the instance right now."
        },
        KnowledgeHostWords::Unreadable => "The file could not be read on this computer.",
        KnowledgeHostWords::Failed => {
            "The instance answered something unexpected. Try again in a moment."
        },
    }
}
