//! The knowledge document page: the words in English.

use super::DocumentWords;

#[must_use]
pub(super) const fn text(key: DocumentWords) -> &'static str {
    match key {
        DocumentWords::Page => "Document",
        DocumentWords::Crumbs => "Where this document sits",
        DocumentWords::Properties => "Properties",
        DocumentWords::ShowProperties => "Show the properties",
        DocumentWords::HideProperties => "Hide the properties",
        DocumentWords::NoProperties => "This space declares no properties.",
        DocumentWords::Property => "{{name}}: {{value}}",
        DocumentWords::Yes => "Yes",
        DocumentWords::No => "No",
        DocumentWords::NotSet => "Not set",
        DocumentWords::Revision => "Revision {{number}}, edited by {{who}} {{ago}}",
        DocumentWords::RevisionAnon => "Revision {{number}}, edited {{ago}}",
        DocumentWords::Files => "Files",
        DocumentWords::File => "{{name}}, {{size}} KB",
        DocumentWords::Image => "Image {{name}}, {{size}} KB",
        DocumentWords::EmptyBody => "This document has no text yet.",
        DocumentWords::Loading => "Loading the document",
        DocumentWords::Offline => "You are offline. This is the copy from your last visit.",
        DocumentWords::Refused => "You cannot open this document",
        DocumentWords::Failed => "The document did not load",
        DocumentWords::Retry => "Try again",
        DocumentWords::NoDocumentTitle => "No document open",
        DocumentWords::NoDocument => "Choose a document in the tree.",
        DocumentWords::Title => "Title",
        DocumentWords::Editor => "Edit the Markdown",
        DocumentWords::Body => "Document text",
        DocumentWords::Source => "Markdown source",
        DocumentWords::Save => "Save",
        DocumentWords::Cancel => "Cancel",
        DocumentWords::Clean => "No changes",
        DocumentWords::Dirty => "Unsaved changes",
        DocumentWords::Saving => "Saving",
        DocumentWords::Saved => "Saved",
        DocumentWords::SaveFailed => "The save did not go through",
        DocumentWords::SaveOffline => {
            "Saving needs a connection. Your changes stay here until you are back online."
        },
        DocumentWords::ConflictTitle => "Someone saved a newer version",
        DocumentWords::Conflict => {
            "{{who}} saved revision {{number}} {{ago}}, while you were editing."
        },
        DocumentWords::ConflictNext => {
            "Keep yours to save over it, or load theirs and lose your edits."
        },
        DocumentWords::Someone => "Someone",
        DocumentWords::KeepMine => "Keep my version",
        DocumentWords::TakeTheirs => "Load their version",
        DocumentWords::DiscardTitle => "Discard your changes?",
        DocumentWords::DiscardText => "Your edits to this document are lost.",
        DocumentWords::Discard => "Discard",
        DocumentWords::KeepEditing => "Keep editing",
        DocumentWords::CmdCrumb => "Go to a folder above",
        DocumentWords::CmdProperties => "Show or hide the properties",
        DocumentWords::CmdFlag => "Switch a yes or no property",
        DocumentWords::CmdOpenChoice => "Choose a property value",
        DocumentWords::CmdCloseChoice => "Close the property choices",
        DocumentWords::CmdChoose => "Set the property value",
        DocumentWords::CmdTag => "Add or remove a tag",
        DocumentWords::CmdFile => "Open a file of the document",
        DocumentWords::CmdSave => "Save the document",
        DocumentWords::CmdDiscard => "Cancel the edit",
        DocumentWords::CmdConfirmDiscard => "Discard the changes",
        DocumentWords::CmdKeepEditing => "Go back to editing",
        DocumentWords::CmdKeepMine => "Keep my version and save",
        DocumentWords::CmdTakeTheirs => "Load the newer version",
        DocumentWords::CmdRetry => "Load the document again",
    }
}
