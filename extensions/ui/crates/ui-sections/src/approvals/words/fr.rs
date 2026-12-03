//! What the Approvals section says in French.

use super::ApprovalsSay;

#[must_use]
pub(super) const fn text(key: ApprovalsSay) -> &'static str {
    match key {
        ApprovalsSay::WithheldHere => "{{what}} n'est pas encore disponible sur cet appareil.",
        ApprovalsSay::CanQueue => "La lecture des approbations",
        ApprovalsSay::CanDetail => "L'ouverture d'une demande",
        ApprovalsSay::CanLasting => "L'autorisation au-delà de cet appel",
        ApprovalsSay::CanReason => "Le refus avec un motif",
        ApprovalsSay::Lapsed => "Cette demande a déjà reçu une réponse ou a expiré.",
        ApprovalsSay::Unreachable => "L'instance est injoignable.",
        ApprovalsSay::Gone => "Cette demande n'est plus en attente.",
    }
}
