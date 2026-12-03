//! The open document's words in English.

use super::WorkspaceWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: WorkspaceWords) -> &'static str {
    match key {
        WorkspaceWords::Workspace => "Open document",
        WorkspaceWords::Bar => "Document tools",
        WorkspaceWords::BackToDrive => "Back to the Drive",
        WorkspaceWords::Outline => "Contents",
        WorkspaceWords::ShowOutline => "Show contents",
        WorkspaceWords::HideOutline => "Hide contents",
        WorkspaceWords::ShowMarks => "Show comments on the document",
        WorkspaceWords::HideMarks => "Hide comments on the document",
        WorkspaceWords::ShowDrawer => "Show the side panel",
        WorkspaceWords::HideDrawer => "Hide the side panel",
        WorkspaceWords::Present => "Present",
        WorkspaceWords::ExitPresent => "Exit presentation",
        WorkspaceWords::Share => "Share",
        WorkspaceWords::ShareLevel => {
            "Your access does not let you share this document: its owner can."
        },
        WorkspaceWords::Download => "Download",
        WorkspaceWords::Mode => "Mode",
        WorkspaceWords::ModeRead => "Read",
        WorkspaceWords::ModeEdit => "Edit",
        WorkspaceWords::EditLater => {
            "Editing comes in a later version. Read and comment here, or open the document in the browser."
        },
        WorkspaceWords::EditLevel => {
            "Your access lets you read this document: its owner can let you edit it."
        },
        WorkspaceWords::CmdEdit => "Edit the document",
        WorkspaceWords::CmdRead => "Read the document",
        WorkspaceWords::HereNow => "Here now: {{names}}",
        WorkspaceWords::MoreHere => "+{{count}}",
        WorkspaceWords::Loading => "Loading the document",
        WorkspaceWords::NextOpen => "Open it in the browser instead.",
        WorkspaceWords::ImageLoading => "Drawing the image",
        WorkspaceWords::PdfPrevious => "Previous page",
        WorkspaceWords::PdfNext => "Next page",
        WorkspaceWords::PdfPage => "{{page}} / {{count}}",
        WorkspaceWords::PdfPageLoading => "Drawing the page",
        WorkspaceWords::Unknown => "This kind of file does not show here. Download it to open it.",
        WorkspaceWords::Unviewable => {
            "This device cannot show this file here. Download it to open it."
        },
        WorkspaceWords::Empty => "This document is empty.",
        WorkspaceWords::MarksHere => "Comments here: {{count}}",
        WorkspaceWords::Details => "Details",
        WorkspaceWords::History => "History",
        WorkspaceWords::NoHistory => "No revisions recorded yet.",
        WorkspaceWords::Comments => "Comments",
        WorkspaceWords::CommentsLoading => "Loading the comments",
        WorkspaceWords::NextComments => "Open the tab again to retry.",
        WorkspaceWords::Filter => "Which comments",
        WorkspaceWords::FilterOpen => "Open ({{count}})",
        WorkspaceWords::FilterResolved => "Resolved ({{count}})",
        WorkspaceWords::NoOpen => {
            "No open comments. Select text in the document, or press New comment."
        },
        WorkspaceWords::NoResolved => "No resolved comments.",
        WorkspaceWords::NewComment => "New comment",
        WorkspaceWords::ReadOnly => "You can read this document and its comments, not write them.",
        WorkspaceWords::PdfNoComments => "A PDF does not take comments.",
        WorkspaceWords::AnchorOn => "On “{{quote}}”",
        WorkspaceWords::CommentGone => "This comment is no longer on the document.",
        WorkspaceWords::Reply => "Reply",
        WorkspaceWords::ReplyField => "Reply, or mention @Agent",
        WorkspaceWords::SendReply => "Send",
        WorkspaceWords::CancelReply => "Cancel",
        WorkspaceWords::Resolve => "Resolve",
        WorkspaceWords::Reopen => "Reopen",
        WorkspaceWords::Resolved => "Resolved",
        WorkspaceWords::NextThread => "Try again, or open the document in the browser.",
        WorkspaceWords::CmdBack => "Go back to the Drive",
        WorkspaceWords::CmdOutline => "Show or hide the contents",
        WorkspaceWords::CmdMarks => "Show or hide the comments on the document",
        WorkspaceWords::CmdDrawer => "Show or hide the side panel",
        WorkspaceWords::CmdHeading => "Go to this heading",
        WorkspaceWords::CmdPresent => "Present the document full screen",
        WorkspaceWords::CmdExitPresent => "Exit the presentation",
        WorkspaceWords::CmdShare => "Share this document",
        WorkspaceWords::CmdDownload => "Download this document",
        WorkspaceWords::CmdPrevious => "Go to the previous page",
        WorkspaceWords::CmdNext => "Go to the next page",
        WorkspaceWords::CmdNewComment => "Comment on the document",
        WorkspaceWords::CmdSendComment => "Send the comment",
        WorkspaceWords::CmdOpenThread => "Show this comment",
        WorkspaceWords::CmdReplyTo => "Reply to this comment",
        WorkspaceWords::CmdSendReply => "Send the reply",
        WorkspaceWords::CmdCancelReply => "Discard the reply",
        WorkspaceWords::CmdResolve => "Resolve this comment",
        WorkspaceWords::CmdReopen => "Reopen this comment",
        WorkspaceWords::CmdShowOpen => "Show the open comments",
        WorkspaceWords::CmdShowResolved => "Show the resolved comments",
        WorkspaceWords::PaneMore => "More actions",
        WorkspaceWords::PaneInfo => "Details, comments and history",
        WorkspaceWords::OpenInDrive => "Open in the Drive",
        WorkspaceWords::CmdOpenInDrive => "Open the document on the Drive page",
        WorkspaceWords::CmdMore => "Show more document actions",
        WorkspaceWords::CmdCloseMore => "Close the document's more actions",
    }
}
