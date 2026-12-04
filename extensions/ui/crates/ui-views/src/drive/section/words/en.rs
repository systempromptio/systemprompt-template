//! The Drive section's pages in English.

use super::DriveWords;

#[must_use]
pub(super) const fn text(key: DriveWords) -> &'static str {
    if let Some(word) = head(key) {
        return word;
    }
    if let Some(word) = middle(key) {
        return word;
    }
    tail(key)
}

const fn head(key: DriveWords) -> Option<&'static str> {
    match key {
        DriveWords::Title | DriveWords::Top => Some("Drive"),
        DriveWords::Scopes => Some("Which documents"),
        DriveWords::Recent => Some("Recent"),
        DriveWords::Mine => Some("My files"),
        DriveWords::Shared => Some("Shared"),
        DriveWords::Search => Some("Search by name"),
        DriveWords::ClearSearch => Some("Clear the search"),
        DriveWords::BackTo => Some("Back to {{folder}}"),
        DriveWords::Path => Some("Path"),
        DriveWords::SortName | DriveWords::NameLabel => Some("Name"),
        DriveWords::SortModified => Some("Last modified"),
        DriveWords::SortKind => Some("Type"),
        DriveWords::SortBy => Some("Sort: {{key}}"),
        DriveWords::SortTitle => Some("Sort by"),
        DriveWords::New => Some("New"),
        DriveWords::NewTitle => Some("Add to this folder"),
        DriveWords::NewFolder => Some("New folder"),
        DriveWords::NewDocument => Some("New document"),
        DriveWords::NewSheet => Some("New spreadsheet"),
        DriveWords::NewDeck => Some("New presentation"),
        DriveWords::Upload => Some("Upload a file"),
        DriveWords::Uploading => Some("Uploading {{name}}…"),
        DriveWords::UploadFailed => Some("{{name}} was not uploaded"),
        DriveWords::Loading => Some("Loading documents"),
        DriveWords::EmptyFolder => {
            Some("This folder is empty. Add a folder, a document or a file with New.")
        },
        DriveWords::EmptyRecent => {
            Some("Nothing opened lately. Documents you open or change appear here.")
        },
        DriveWords::EmptyShared => Some("Nothing is shared with you yet."),
        DriveWords::NoMatches => Some("No name matches “{{query}}”."),
        DriveWords::ListFailed => Some("The documents could not be read"),
        DriveWords::Offline => Some("You are offline"),
        DriveWords::Retry => Some("Try again"),
        DriveWords::More => Some("Show more"),
        DriveWords::Folder => Some("Folder"),
        DriveWords::KindMarkdown => Some("Markdown"),
        DriveWords::KindText => Some("Text"),
        DriveWords::KindWord => Some("Document"),
        DriveWords::KindSlides => Some("Slides"),
        DriveWords::KindSheet => Some("Spreadsheet"),
        DriveWords::KindPdf => Some("PDF"),
        DriveWords::KindImage => Some("Image"),
        DriveWords::KindOther => Some("File"),
        _ => None,
    }
}

const fn middle(key: DriveWords) -> Option<&'static str> {
    match key {
        DriveWords::OwnedBy => Some("From {{owner}}"),
        DriveWords::Actions => Some("Actions for {{name}}"),
        DriveWords::Open => Some("Open"),
        DriveWords::Rename | DriveWords::RenameTitle => Some("Rename"),
        DriveWords::Move => Some("Move"),
        DriveWords::Copy => Some("Make a copy"),
        DriveWords::Share => Some("Share"),
        DriveWords::Select => Some("Select"),
        DriveWords::Trash => Some("Move to trash"),
        DriveWords::SelectedCount => Some("{{count}} selected"),
        DriveWords::SelectAll => Some("Select all"),
        DriveWords::Done => Some("Done"),
        DriveWords::Picked => Some("Selected"),
        DriveWords::Save => Some("Save"),
        DriveWords::Create => Some("Create"),
        DriveWords::Cancel => Some("Cancel"),
        DriveWords::MoveTitle => Some("Move to"),
        DriveWords::CopyTitle => Some("Copy to"),
        DriveWords::MoveHere => Some("Move here"),
        DriveWords::CopyHere => Some("Copy here"),
        DriveWords::NoFolders => Some("No folders in here."),
        DriveWords::TrashTitle => Some("Move to trash?"),
        DriveWords::TrashOne => {
            Some("“{{name}}” will leave the Drive. You can put it back straight after.")
        },
        DriveWords::TrashFolder => {
            Some("The folder “{{name}}” will be deleted. This cannot be undone.")
        },
        DriveWords::TrashMany => {
            Some("{{count}} items will leave the Drive. Folders among them are deleted for good.")
        },
        DriveWords::Trashed => Some("“{{name}}” moved to trash."),
        DriveWords::Undo => Some("Undo"),
        DriveWords::Dismiss => Some("Dismiss"),
        DriveWords::Comments => Some("Comments"),
        DriveWords::CommentsCount => Some("Comments ({{count}})"),
        DriveWords::NoComments => Some("No comments yet. Write the first one below."),
        DriveWords::AddComment => Some("Add a comment"),
        DriveWords::Post => Some("Post"),
        DriveWords::Resolve => Some("Resolve"),
        DriveWords::Reopen => Some("Reopen"),
        DriveWords::Resolved => Some("Resolved"),
        DriveWords::Revisions => Some("Revisions"),
        DriveWords::NoRevisions => Some("No revisions yet."),
        DriveWords::ByAgent => Some("{{name}} (agent)"),
        _ => None,
    }
}

const fn tail(key: DriveWords) -> &'static str {
    match key {
        DriveWords::Restore => "Restore",
        DriveWords::RestoreTitle => "Restore this revision?",
        DriveWords::RestoreBody => {
            "The document goes back to this revision as a new one. Nothing is lost."
        },
        DriveWords::Earlier => "You are reading an earlier revision.",
        DriveWords::Latest => "Back to the latest",
        DriveWords::Proposed => "The restore waits for review before it lands.",
        DriveWords::DocLoading => "Loading the document",
        DriveWords::NoPreview => "This kind of file has no preview here.",
        DriveWords::EmptyDoc => "This document is empty.",
        DriveWords::DocFailed => "The document could not be shown",
        DriveWords::PageOf => "Page view of {{name}}",
        DriveWords::ShareTitle => "Share “{{name}}”",
        DriveWords::FindPeople => "Add people by name or email",
        DriveWords::Find => "Find",
        DriveWords::Level => "Access for new people",
        DriveWords::CanView => "Can view",
        DriveWords::CanComment => "Can comment",
        DriveWords::CanEdit => "Can edit",
        DriveWords::CanShare => "Can share",
        DriveWords::Owner => "Owner",
        DriveWords::Add => "Add",
        DriveWords::Invite => "Invite {{email}}",
        DriveWords::NobodyFound => "Nobody matches. Type a whole email address to invite them.",
        DriveWords::People => "People with access",
        DriveWords::OnlyOwner => "Only {{owner}} has access.",
        DriveWords::Inherited => "From the folder {{folder}}",
        DriveWords::Remove => "Remove",
        DriveWords::Invites => "Invites",
        DriveWords::InviteWaiting => "Not accepted yet",
        DriveWords::InviteClaimed => "Accepted",
        DriveWords::Links => "Public links",
        DriveWords::NoLinks => "No public link. Anyone holding a link can read the document.",
        DriveWords::CreateLink => "Create a public link",
        DriveWords::LinkMade => "Link created. Copy it now: it is shown only once.",
        DriveWords::CopyLink => "Copy the link",
        DriveWords::LinkOpened => "Opened {{count}} times",
        DriveWords::LinkExpires => "Until {{date}}",
        DriveWords::Revoke => "Revoke",
        DriveWords::ShareLoading => "Reading who has access",
        // Why: every key is answered above; the other two tables own the rest.
        _ => "",
    }
}
