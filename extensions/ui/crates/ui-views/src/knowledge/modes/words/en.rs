//! The document modes: the words in English.

use super::ModesWords;

#[must_use]
pub(super) const fn text(key: ModesWords) -> &'static str {
    match key {
        ModesWords::Mode => "Document view",
        ModesWords::Read => "View",
        ModesWords::Edit => "Edit",
        ModesWords::Source => "Markdown",
        ModesWords::NoRights => "You can read this document, not edit it",
        ModesWords::Locked => "Edit it at its Git source",
        ModesWords::Trashed => "This document is in the trash: restore it to edit it",
        ModesWords::Offline => "Editing needs a connection",
        ModesWords::CmdRead => "View the document",
        ModesWords::CmdEdit => "Edit the document",
        ModesWords::CmdSource => "Show the Markdown source",
    }
}
