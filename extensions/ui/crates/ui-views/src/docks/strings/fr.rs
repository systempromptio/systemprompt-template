//! The docks' words in French.

use super::DockWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: DockWords) -> &'static str {
    match key {
        DockWords::Dock => "En attente de vous",
        DockWords::Question => "Question de l’assistant",
        DockWords::Answer => "Répondre",
        DockWords::NextQuestion => "Question suivante",
        DockWords::Skip => "Passer",
        DockWords::Sending => "Envoi de votre réponse",
        DockWords::Skipping => "Question passée",
        DockWords::OwnAnswer => "Votre propre réponse",
        DockWords::OwnPlaceholder => "Ou saisissez votre propre réponse",
        DockWords::Options => "Options",
        DockWords::Offline => {
            "Votre réponse est conservée et sera envoyée au retour de la connexion."
        },
        DockWords::RefusedTitle => "Réponse non enregistrée",
        DockWords::NextAnswer => "Répondez à nouveau, ou passez la question.",
        DockWords::Show => "Afficher",
        DockWords::BringForward => "Mettre en avant une demande en attente",
        DockWords::Hide => "Abaisser la demande en attente",
        DockWords::Unhide => "Afficher la demande en attente",
        DockWords::Focus => "Aller à la demande en attente",
        DockWords::ApproveHead => "Approuver la demande en attente",
        DockWords::DenyHead => "Refuser la demande en attente",
        DockWords::PermissionTitle => "Autorisation requise",
        DockWords::Deny => "Refuser",
        DockWords::DenyWithReason => "Refuser avec un motif",
        DockWords::AllowOnce => "Autoriser une fois",
        DockWords::AllowAlways => "Toujours autoriser",
        DockWords::ConfirmAlways => "Confirmer",
        DockWords::Cancel => "Annuler",
        DockWords::Back => "Retour",
        DockWords::Reason => "Motif du refus",
        DockWords::ReasonPlaceholder => "Dites à l’assistant quoi faire à la place",
        DockWords::Queued => {
            "En file d’attente, non envoyé : l’envoi se fera au retour de la connexion. Si la demande expire avant, l’appel n’est pas exécuté."
        },
        DockWords::NextApproval => "Autorisez-la ou refusez-la à nouveau.",
        DockWords::Previous => "Précédente",
        DockWords::Next => "Suivante",
        DockWords::PreviousNamed => "Demande en attente précédente",
        DockWords::NextNamed => "Demande en attente suivante",
        DockWords::Expand => "Afficher plus",
        DockWords::Collapse => "Afficher moins",
        DockWords::ToggleExpand => "Afficher plus ou moins de la demande en attente",
        DockWords::SignInTitle => "Connexion expirée",
        DockWords::SignIn => "Se reconnecter",
        DockWords::SignInBody => {
            "Votre connexion a expiré. Reconnectez-vous pour continuer à travailler."
        },
        DockWords::SignInBodyNamed => {
            "Votre connexion à {{name}} a expiré. Reconnectez-vous pour continuer à travailler."
        },
        DockWords::OfflineTitle => "Pas de connexion",
        DockWords::OfflineSaved => "Votre travail est enregistré sur cet appareil.",
        DockWords::OfflineUnsaved => "Rien n’a été enregistré depuis la perte de connexion.",
        DockWords::QueuedOne => "{{count}} action attend d’être envoyée au retour de la connexion.",
        DockWords::QueuedOther => {
            "{{count}} actions attendent d’être envoyées au retour de la connexion."
        },
        DockWords::LoweredOffline => "Pas de connexion. Vous pouvez continuer à écrire.",
        DockWords::LoweredQueued => "Pas de connexion. {{count}} en attente d’envoi.",
        DockWords::KeepWriting => "Continuer à écrire",
        DockWords::Retry => "Réessayer",
        DockWords::Retrying => "Nouvelle tentative",
        DockWords::RetryConnection => "Réessayer la connexion",
        DockWords::RetrySend => "Réessayer l’envoi qui a échoué",
        DockWords::SendFailedTitle => "Message non envoyé",
        DockWords::NextSend => "Réessayez, ou modifiez le brouillon et renvoyez-le.",
        DockWords::EditDraft => "Modifier le brouillon",
        DockWords::Discard => "Abandonner",
        DockWords::DiscardDraft => "Abandonner le brouillon non envoyé",
        DockWords::ReviewTitle => "Session rétablie",
        DockWords::Reverted => {
            "Retour à un message précédent. Envoyer un message le rend définitif."
        },
        DockWords::Restore => "Restaurer",
        DockWords::Restoring => "Restauration de la session",
        DockWords::NextRestore => {
            "Restaurez à nouveau, ou continuez à écrire pour rendre le retour définitif."
        },
        DockWords::SignInPalette => "Se reconnecter à l’instance",
        DockWords::EditDraftPalette => "Modifier le brouillon non envoyé",
        DockWords::RestorePalette => "Restaurer la session rétablie",
        DockWords::SkipPalette => "Passer la question en attente",
        DockWords::WidenPalette => "Toujours autoriser la demande en attente",
        DockWords::ReasonPalette => "Refuser la demande en attente avec un motif",
        DockWords::AllowNamed => "Autoriser une fois : {{title}}",
        DockWords::DenyNamed => "Refuser : {{title}}",
        DockWords::AlwaysNamed => "Toujours autoriser sous {{root}}",
        DockWords::Widens => {
            "Autoriser désormais toute demande {{permission}} relevant de cette règle, sans demander ?"
        },
        DockWords::Rule => "Votre règle {{permission}}",
        DockWords::QuestionOf => "Question {{at}} sur {{total}}",
        DockWords::Place => "{{at}} sur {{total}}",
        DockWords::AnnounceApproval => "Approbation requise : {{title}}",
        DockWords::AnnounceQuestion => "L’assistant demande : {{question}}",
        DockWords::AnnounceNotice => "Avis : {{title}}",
        DockWords::AnnouncePlace => "{{words}}, {{place}} en attente",
    }
}
