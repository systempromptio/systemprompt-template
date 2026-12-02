//! The approvals page's words in English.

use super::ApprovalWords;

#[must_use]
pub(super) const fn text(key: ApprovalWords) -> &'static str {
    match key {
        ApprovalWords::Approvals => "Approvals",
        ApprovalWords::List => "Approval requests and recent decisions",
        ApprovalWords::Waiting => "Waiting for you",
        ApprovalWords::Recent => "Recent decisions",
        ApprovalWords::Empty => "Nothing is waiting for you and nothing was decided recently.",
        ApprovalWords::Unavailable => "Approvals unavailable",
        ApprovalWords::Retry => "Retry",
        ApprovalWords::LapsesNow => "Lapses now",
        ApprovalWords::LapsesMinutes => "Lapses in {{count}} min",
        ApprovalWords::LapsesHours => "Lapses in {{hours}} h {{minutes}} min",
        ApprovalWords::Allowed => "Approved once",
        ApprovalWords::AllowedForSession => "Approved for the session",
        ApprovalWords::AllowedAlways => "Always allowed",
        ApprovalWords::Denied => "Denied",
        ApprovalWords::ByYou => "{{decision}} by you",
        ApprovalWords::Elsewhere => "{{decision}} on another device",
        ApprovalWords::TimedOut => "Timed out",
        ApprovalWords::WaitingLabel => "{{tool}}, asked by {{agent}}",
        ApprovalWords::CmdOpen => "Open this request",
        ApprovalWords::CmdReload => "Reload the approvals",
    }
}
