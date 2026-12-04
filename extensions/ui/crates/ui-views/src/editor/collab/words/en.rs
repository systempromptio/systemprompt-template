//! The live session's words in English.

use super::CollabWords;

#[must_use]
pub(super) const fn text(key: CollabWords) -> &'static str {
    match key {
        CollabWords::Connecting => "Connecting to the live document",
        CollabWords::Saved => "Saved",
        CollabWords::Saving => "Saving…",
        CollabWords::Unsaved => "Unsaved changes",
        CollabWords::Contended => "Others are saving too: yours follows in a moment",
        CollabWords::CatchingUp => "Catching up…",
        CollabWords::Reconnecting => "Reconnecting…",
        CollabWords::Offline => "Offline",
        CollabWords::OfflineWaiting => "Offline: {{count}} changes wait to be sent",
        CollabWords::Refused => "Change refused: reloaded",
        CollabWords::RefusedCause => {
            "The server refused your last change, so the document was loaded again without it."
        },
        CollabWords::AccessChanged => "Your access changed; unsent edits were not kept",
        CollabWords::AccessChangedCause => {
            "While you were away your access to this document changed, and it no longer lets you edit."
        },
        CollabWords::Revoked => "Access removed",
        CollabWords::RevokedCause => {
            "You no longer have access to this document. Changes not yet saved were not kept."
        },
        CollabWords::Unavailable => "Editing is not available with this sign-in.",
        CollabWords::UnavailableCause => {
            "Sign in as yourself to edit this document here. You can keep reading it meanwhile."
        },
        CollabWords::SignIn => "Sign in as yourself",
        CollabWords::ReadOnly => "You can read this document, not edit it.",
        CollabWords::CommentOnly => "You can comment on this document, not edit it.",
        CollabWords::TryNow => "Try now",
        CollabWords::HereNow => "Here now: {{names}}",
        CollabWords::MoreHere => "+{{count}}",
        CollabWords::Editing => "editing",
        CollabWords::Commenting => "commenting",
        CollabWords::Viewing => "viewing",
        CollabWords::Face => "{{name}} ({{state}})",
        CollabWords::FacePlace => "{{name}} ({{state}}), at “{{place}}”",
        CollabWords::Assistant => "Claude Code for {{name}}",
        CollabWords::CaretHere => "{{name}} is here",
        CollabWords::CmdRetry => "Reconnect to the live document now",
        CollabWords::CmdFollow => "Go to where this person is in the document",
        CollabWords::CmdSignIn => "Sign in as yourself to edit this document",
    }
}
