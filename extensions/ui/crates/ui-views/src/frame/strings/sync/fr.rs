//! The sync line's words in French.

use super::SyncWords;

#[must_use]
pub(super) const fn text(key: SyncWords) -> &'static str {
    match key {
        SyncWords::AgoNow => "à l'instant",
        SyncWords::AgoMinutes => "il y a {{count}} min",
        SyncWords::AgoHours => "il y a {{count}} h",
        SyncWords::AgoDays => "il y a {{count}} j",
        SyncWords::CauseUnreachable => "l'instance est injoignable",
        SyncWords::CauseRateLimited => "l'instance limite le débit des requêtes",
        SyncWords::CauseRefused => "l'instance a refusé la connexion",
        SyncWords::CauseKeyChanged => "la clé de l'instance a changé",
        SyncWords::CauseBadSignature => "une signature n'a pas pu être vérifiée",
        SyncWords::CauseStale => "l'instance a envoyé des données périmées",
        SyncWords::CauseInvalid => "l'instance a envoyé des données illisibles",
        SyncWords::CauseInsecure => "la connexion n'est pas sécurisée",
        SyncWords::CauseService => "l'instance a rencontré une erreur",
        SyncWords::CauseNoHost => "l'instance ne fournit pas l'application de bureau",
        SyncWords::CauseNotEnabled => "l'application de bureau n'est pas activée pour ce compte",
        SyncWords::OfflineSinceCause => "Hors ligne depuis {{ago}} : {{cause}}",
        SyncWords::FailedCause => "Échec de la synchronisation {{ago}} : {{cause}}",
        SyncWords::Inactive => "Ce n'est pas l'instance active",
        SyncWords::NoSync => "Pas encore synchronisé",
        SyncWords::Waiting => "En attente de synchronisation",
        SyncWords::Syncing => "Synchronisation",
        SyncWords::Synced => "Synchronisé {{ago}}",
        SyncWords::OfflineSince => "Hors ligne depuis {{ago}}",
        SyncWords::SyncFailed => "Échec de la synchronisation {{ago}}",
        SyncWords::FixRetry => "Réessayer",
        SyncWords::FixSignIn => "Se connecter",
        SyncWords::FixReviewKey => "Examiner la clé",
        SyncWords::FixDetails => "Détails",
        SyncWords::InstanceWithHost => "{{label}} ({{host}})",
    }
}
