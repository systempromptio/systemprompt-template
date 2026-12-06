//! The cloud chat's words in English.

use super::CloudChatWords;

#[must_use]
pub(super) const fn text(key: CloudChatWords) -> &'static str {
    match key {
        CloudChatWords::Title => "Cloud chat",
        CloudChatWords::Back => "Back to the run",
        CloudChatWords::You => "You",
        CloudChatWords::Cloud => "Cloud",
        CloudChatWords::Working => "Working",
        CloudChatWords::Withdrawn => "Withdrawn before Cloud answered",
        CloudChatWords::Withdraw => "Withdraw the question",
        CloudChatWords::Draft => "Follow-up",
        CloudChatWords::DraftHint => "Ask Cloud to carry on with this task",
        CloudChatWords::Send => "Send",
        CloudChatWords::Loading => "Reading the run's chat…",
        CloudChatWords::Empty => "No messages yet.",
        CloudChatWords::Waiting => "Waiting for Cloud to get ready (try {{attempt}})",
        CloudChatWords::Unavailable => "Cloud is not available",
        CloudChatWords::Refused => "Cloud refused this request.",
        CloudChatWords::Unpaid => "This account has used its Cloud allowance.",
        CloudChatWords::Revoked => "This account no longer has access to Cloud.",
        CloudChatWords::Unreachable => "Cloud could not be reached.",
        CloudChatWords::Withheld => "No instance is applied, so this window cannot reach Cloud.",
        CloudChatWords::Stranded => "This reply stopped before it finished.",
        CloudChatWords::Gone => "This chat is no longer on the instance.",
        CloudChatWords::TryAgain => "Try again",
        CloudChatWords::CmdBack => "Cloud chat: back to the run",
        CloudChatWords::CmdSend => "Cloud chat: send the follow-up",
        CloudChatWords::CmdWithdraw => "Cloud chat: withdraw the question",
        CloudChatWords::CmdRetry => "Cloud chat: try again",
    }
}
