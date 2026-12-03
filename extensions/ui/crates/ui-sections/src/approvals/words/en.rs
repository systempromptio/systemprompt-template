//! What the Approvals section says in English.

use super::ApprovalsSay;

#[must_use]
pub(super) const fn text(key: ApprovalsSay) -> &'static str {
    match key {
        ApprovalsSay::WithheldHere => "{{what}} is not available on this device yet.",
        ApprovalsSay::CanQueue => "Reading the approvals",
        ApprovalsSay::CanDetail => "Opening a request",
        ApprovalsSay::CanLasting => "Allowing beyond this one call",
        ApprovalsSay::CanReason => "Denying with a reason",
        ApprovalsSay::Lapsed => "This request was already answered or has lapsed.",
        ApprovalsSay::Unreachable => "The instance cannot be reached.",
        ApprovalsSay::Gone => "This request is no longer waiting.",
    }
}
