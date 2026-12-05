//! A run's words in French.

use super::RunWords;

#[must_use]
pub(super) const fn text(key: RunWords) -> &'static str {
    match key {
        RunWords::Running => "En cours",
        RunWords::WaitingApproval => "En attente d'approbation",
        RunWords::Idle => "Inactive",
        RunWords::Offline => "Hors ligne",
        RunWords::Completed => "Terminée",
        RunWords::Failed => "Échouée",
        RunWords::Cancelled => "Annulée",
        RunWords::Released => "En pause jusqu'à votre prochain message",
        RunWords::ModeLocal => "Locale",
        RunWords::ModeSandboxed => "Isolée",
        RunWords::ModeRemote => "Distante",
        RunWords::Started => "Démarrée",
        RunWords::Finished => "Finie",
        RunWords::Error => "Erreur",
        RunWords::Step => "Étape",
        RunWords::Message => "Message",
        RunWords::Tool => "Outil",
        RunWords::State => "État",
        RunWords::Event => "Événement",
    }
}
