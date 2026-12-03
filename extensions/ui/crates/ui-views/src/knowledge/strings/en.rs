//! The knowledge base's words in English.

use super::KnowledgeWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: KnowledgeWords) -> &'static str {
    match key {
        KnowledgeWords::Title => "Brain",
        KnowledgeWords::Description => {
            "Documentation from Odoo Knowledge, in the spaces your Odoo user can open."
        },
        KnowledgeWords::Search => "Search knowledge",
        KnowledgeWords::SearchHint => {
            "Ask a full question, for example \"how long are backups kept\"."
        },
        KnowledgeWords::SearchEmpty => {
            "No documents match. Try a question, for example \"how long are backups kept\"."
        },
        KnowledgeWords::SearchResults => "Search results",
        KnowledgeWords::Tree => "Documents",
        KnowledgeWords::FooterTitle => "Odoo Knowledge",
        KnowledgeWords::FooterText => "As {{user}}. You see what your Odoo user can see.",
        KnowledgeWords::Access => "Access",
        KnowledgeWords::Edit => "Edit",
        KnowledgeWords::EditLocked => "Edit it at its Git source",
        KnowledgeWords::EditNoRights => "You can read this document, not edit it",
        KnowledgeWords::Save => "Save",
        KnowledgeWords::Cancel => "Cancel",
        KnowledgeWords::Source => "Markdown source",
        KnowledgeWords::Editor => "Edit the Markdown",
        KnowledgeWords::Mode => "Document view",
        KnowledgeWords::ModeView => "View",
        KnowledgeWords::ModeMarkdown => "Markdown",
        KnowledgeWords::Language => "Language",
        KnowledgeWords::OriginManaged => "Git",
        KnowledgeWords::OriginMirror => "Git, read-only",
        KnowledgeWords::OriginNative => "Native",
        KnowledgeWords::MetaType => "Type",
        KnowledgeWords::MetaOwner => "Owner",
        KnowledgeWords::MetaCanon => "Canonical state",
        KnowledgeWords::MetaUpdated => "Updated",
        KnowledgeWords::CanonVerified => "Verified until {{date}}",
        KnowledgeWords::CanonDraft => "Draft, nobody signed it yet",
        KnowledgeWords::CanonSource => "Maintained by source",
        KnowledgeWords::NoticeSaved => "Saved in Odoo.",
        KnowledgeWords::NoticeSavedText => {
            "The last edit reaches {{repo}} with the next scheduled publication. Nothing for you to do."
        },
        KnowledgeWords::NoticeMirror => "Mirrored from Git, read-only.",
        KnowledgeWords::NoticeMirrorText => {
            "Edit it at its source: {{repo}}. Odoo picks up the change on the next synchronisation."
        },
        KnowledgeWords::AccessLede => {
            "Odoo Knowledge decides who can open and change this document. You: {{role}}."
        },
        KnowledgeWords::AccessMirror => {
            "Read-only for everyone in Odoo, because the document is mirrored from Git. Write access is managed in the repository."
        },
        KnowledgeWords::AccessInherited => "Inherited",
        KnowledgeWords::AccessExplicit => "Explicit",
        KnowledgeWords::AccessFromSpace => "From {{space}}",
        KnowledgeWords::AccessFromDoc => "Set on this document",
        KnowledgeWords::AccessRole => "Access for {{group}}",
        KnowledgeWords::AccessShare => "Share with a group",
        KnowledgeWords::RoleRead => "Can read",
        KnowledgeWords::RoleEdit => "Can edit",
        KnowledgeWords::Loading => "Loading the brain",
        KnowledgeWords::OfflineTitle => "You are offline",
        KnowledgeWords::Offline => "The brain cannot be reached right now.",
        KnowledgeWords::NextOffline => {
            "What already loaded still shows; changes wait for the connection."
        },
        KnowledgeWords::DeniedTitle => "No access",
        KnowledgeWords::Denied => "Your account may not open the brain.",
        KnowledgeWords::DeniedRule => "Your account may not open the brain ({{rule}}).",
        KnowledgeWords::NextDenied => "Ask an administrator for access.",
        KnowledgeWords::FailedTitle => "The brain did not load",
        KnowledgeWords::NextFailed => "Try again in a moment.",
        KnowledgeWords::Retry => "Try again",
        KnowledgeWords::Spaces => "Spaces",
        KnowledgeWords::TreeEmpty => "No spaces to show yet.",
        KnowledgeWords::TreeEmptyLine => {
            "Spaces shared with you show here, each with its documents."
        },
        KnowledgeWords::SpaceEmpty => "This space has no documents yet.",
        KnowledgeWords::ChildrenLoading => "Loading the documents",
        KnowledgeWords::ChildrenFailed => "These documents did not load.",
        KnowledgeWords::Folder => "Folder",
        KnowledgeWords::Document => "Document",
        KnowledgeWords::OpenNow => "Open now",
        KnowledgeWords::ReadOnly => "Read only",
        KnowledgeWords::NewDocument => "New document",
        KnowledgeWords::NewFolder => "New folder",
        KnowledgeWords::NewIn => "New in {{name}}",
        KnowledgeWords::Rename => "Rename",
        KnowledgeWords::RenameField => "New name for {{name}}",
        KnowledgeWords::Trash => "Move to the trash",
        KnowledgeWords::Restore => "Restore",
        KnowledgeWords::TrashTitle => "Trash",
        KnowledgeWords::ShowTrash => "Show the trash",
        KnowledgeWords::HideTrash => "Hide the trash",
        KnowledgeWords::TrashEmpty => "The trash is empty.",
        KnowledgeWords::TrashedFrom => "Was in {{space}}",
        KnowledgeWords::MoveList => "Documents of {{space}}, drag one to move it",
        KnowledgeWords::Expand => "Expand {{name}}",
        KnowledgeWords::Collapse => "Collapse {{name}}",
        KnowledgeWords::CmdOpen => "Open the document",
        KnowledgeWords::CmdFocus => "Go to the document in the tree",
        KnowledgeWords::CmdExpand => "Expand the folder",
        KnowledgeWords::CmdCollapse => "Collapse the folder",
        KnowledgeWords::CmdNextRow => "Next document in the tree",
        KnowledgeWords::CmdPreviousRow => "Previous document in the tree",
        KnowledgeWords::CmdFirstRow => "First document in the tree",
        KnowledgeWords::CmdLastRow => "Last document in the tree",
        KnowledgeWords::CmdNewDocument => "New document in the brain",
        KnowledgeWords::CmdNewFolder => "New folder in the brain",
        KnowledgeWords::CmdRename => "Rename the document",
        KnowledgeWords::CmdSaveRename => "Save the new name",
        KnowledgeWords::CmdCancelRename => "Keep the old name",
        KnowledgeWords::CmdTrash => "Move the document to the trash",
        KnowledgeWords::CmdRestore => "Restore the document",
        KnowledgeWords::CmdToggleTrash => "Show or hide the brain's trash",
        KnowledgeWords::CmdRetryTree => "Load the brain again",
        KnowledgeWords::CmdRetryChildren => "Load the folder again",
        KnowledgeWords::Ask => "Ask",
        KnowledgeWords::Clear => "Clear the search",
        KnowledgeWords::Searching => "Searching the brain",
        KnowledgeWords::ResultCount => "{{count}} results",
        KnowledgeWords::ResultIn => "{{title}}, in {{space}}",
        KnowledgeWords::TextOnly => {
            "Searched by words only: search by meaning is not available now."
        },
        KnowledgeWords::Filters => "Filters",
        KnowledgeWords::ShowFilters => "Show the filters",
        KnowledgeWords::HideFilters => "Hide the filters",
        KnowledgeWords::AllSpaces => "All spaces",
        KnowledgeWords::AnyLanguage => "Any language",
        KnowledgeWords::AnswerTitle => "Answer",
        KnowledgeWords::Asking => "Writing the answer",
        KnowledgeWords::Sources => "Sources",
        KnowledgeWords::Citation => "[{{number}}] {{title}}",
        KnowledgeWords::NotFoundTitle => "No answer in the brain",
        KnowledgeWords::NotFound => {
            "No document the brain holds answers this. Try other words, or widen the filters."
        },
        KnowledgeWords::AnswerFailed => "The answer could not be written.",
        KnowledgeWords::CmdAsk => "Ask the brain",
        KnowledgeWords::CmdClear => "Clear the brain search",
        KnowledgeWords::CmdOpenResult => "Open the result",
        KnowledgeWords::CmdNextResult => "Next result",
        KnowledgeWords::CmdPreviousResult => "Previous result",
        KnowledgeWords::CmdToggleFilters => "Show or hide the search filters",
        KnowledgeWords::CmdToggleSpace => "Search in a space or not",
        KnowledgeWords::CmdPickLanguage => "Search in a language",
        KnowledgeWords::CmdAnyLanguage => "Search in any language",
        KnowledgeWords::CmdRetrySearch => "Search again",
        KnowledgeWords::PageTitle => "Knowledge",
        KnowledgeWords::PageDescription => {
            "Your team's documents in spaces: search and ask them, read and edit them, and choose who sees each one."
        },
    }
}
