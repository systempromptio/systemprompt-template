//! The approvals page's words in French.

use super::ApprovalWords;

#[must_use]
pub(super) const fn text(key: ApprovalWords) -> &'static str {
    match key {
        ApprovalWords::Approvals => "Approbations",
        ApprovalWords::List => "Demandes d'approbation et décisions récentes",
        ApprovalWords::Waiting => "En attente de votre réponse",
        ApprovalWords::Recent => "Décisions récentes",
        ApprovalWords::Empty => "Rien ne vous attend et rien n'a été décidé récemment.",
        ApprovalWords::Unavailable => "Approbations indisponibles",
        ApprovalWords::Retry => "Réessayer",
        ApprovalWords::LapsesNow => "Expire maintenant",
        ApprovalWords::LapsesMinutes => "Expire dans {{count}} min",
        ApprovalWords::LapsesHours => "Expire dans {{hours}} h {{minutes}} min",
        ApprovalWords::Allowed => "Approuvé une fois",
        ApprovalWords::AllowedForSession => "Approuvé pour la session",
        ApprovalWords::AllowedAlways => "Toujours autorisé",
        ApprovalWords::Denied => "Refusé",
        ApprovalWords::ByYou => "{{decision}} par vous",
        ApprovalWords::Elsewhere => "{{decision}} sur un autre appareil",
        ApprovalWords::TimedOut => "Expiré",
        ApprovalWords::WaitingLabel => "{{tool}}, demandé par {{agent}}",
        ApprovalWords::CmdOpen => "Ouvrir cette demande",
        ApprovalWords::CmdReload => "Recharger les approbations",
    }
}
