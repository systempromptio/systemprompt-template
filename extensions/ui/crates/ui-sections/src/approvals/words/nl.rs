//! What the Approvals section says in Dutch.

use super::ApprovalsSay;

#[must_use]
pub(super) const fn text(key: ApprovalsSay) -> &'static str {
    match key {
        ApprovalsSay::WithheldHere => "{{what}} is nog niet beschikbaar op dit apparaat.",
        ApprovalsSay::CanQueue => "De goedkeuringen lezen",
        ApprovalsSay::CanDetail => "Een verzoek openen",
        ApprovalsSay::CanLasting => "Toestaan voorbij deze ene aanroep",
        ApprovalsSay::CanReason => "Weigeren met een reden",
        ApprovalsSay::Lapsed => "Dit verzoek is al beantwoord of verlopen.",
        ApprovalsSay::Unreachable => "De instantie is niet bereikbaar.",
        ApprovalsSay::Gone => "Dit verzoek wacht niet meer.",
    }
}
