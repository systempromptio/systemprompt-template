//! The Brain's words in French.

use super::BrainWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: BrainWords) -> &'static str {
    match key {
        BrainWords::Brain => "Brain",
        BrainWords::Facts => "Faits",
        BrainWords::Loading => "Chargement du Brain",
        BrainWords::Search => "Rechercher des faits",
        BrainWords::SearchHint => "Rechercher",
        BrainWords::Filters => "Filtres",
        BrainWords::LoadMore => "Charger plus de faits",
        BrainWords::MoreToLoad => "D'autres faits restent à charger",
        BrainWords::FactDescription => "{{status}}, {{meta}}",
        BrainWords::PinnedDescription => "Épinglé, {{status}}, {{meta}}",
        BrainWords::Retry => "Réessayer",
        BrainWords::NextLoad => "Vérifiez la connexion, puis réessayez.",
        BrainWords::Empty => {
            "Aucun fait pour l'instant ; les propositions de mémoire acceptées arrivent ici."
        },
        BrainWords::NoMatches => "Aucun fait ne correspond.",
        BrainWords::Unavailable => "Brain indisponible",
        BrainWords::OfflineTitle => "Hors ligne",
        BrainWords::Offline => "Les faits s'afficheront au retour de la connexion",
        BrainWords::Saved => "Affichage des faits tels qu'enregistrés {{when}}",
        BrainWords::DeniedTitle => "Brain bloqué par une règle",
        BrainWords::Denied => "Votre compte ne peut pas lire le Brain sur cette instance",
        BrainWords::NextDenied => "Demandez l'accès à un administrateur.",
        BrainWords::AskAccess => "Demander l'accès",
        BrainWords::InvalidSearch => {
            "Cette recherche n'est pas un filtre que le Brain accepte : {{cause}}"
        },
        BrainWords::WithheldTitle => "Brain non disponible ici",
        BrainWords::Withheld => "Cette instance n'autorise pas le Brain pour cette application.",
        BrainWords::NextWithheld => {
            "Demandez à un administrateur d'autoriser l'extension Brain pour cette application sur l'instance."
        },
        BrainWords::DetachedTitle => "Aucune instance connectée",
        BrainWords::Detached => {
            "Le Brain s'affiche dès que cette application est connectée à une instance."
        },
        BrainWords::NextDetached => "Connectez-vous à une instance dans Réglages, Compte.",
        BrainWords::DisabledTitle => "Brain désactivé",
        BrainWords::Disabled => {
            "Cette instance indique que son Brain est désactivé : il n'y a donc ni faits ni propositions à afficher."
        },
        BrainWords::NextDisabled => {
            "Demandez à un administrateur de passer brain.enabled à true dans le profil de l'instance, puis de la redémarrer."
        },
        BrainWords::Fact => "Fait",
        BrainWords::FactLoading => "Chargement du fait",
        BrainWords::CloseFact => "Fermer le fait",
        BrainWords::Source => "Source",
        BrainWords::Recorded => "Enregistré",
        BrainWords::Fields => "Champs",
        BrainWords::Timeline => "Chronologie",
        BrainWords::NoTimeline => "Aucune révision enregistrée.",
        BrainWords::TimelineLabel => "{{change}}, {{by}}, {{when}}",
        BrainWords::Proposals => "Propositions de mémoire",
        BrainWords::Accept => "Accepter",
        BrainWords::Reject => "Rejeter",
        BrainWords::Accepting => "Mémorisation",
        BrainWords::Rejecting => "Rejet en cours",
        BrainWords::Approved => "Proposition acceptée ; le Brain s'en souvient désormais.",
        BrainWords::Rejected => "Proposition rejetée ; rien n'a été mémorisé.",
        BrainWords::RefusedTitle => "Décision refusée",
        BrainWords::NextRefused => "La proposition est de retour dans la file ; décidez à nouveau.",
        BrainWords::PendingOne => "{{count}} proposition en attente",
        BrainWords::PendingOther => "{{count}} propositions en attente",
        BrainWords::From => "Provenant de {{source}}, {{ago}}",
        BrainWords::FactMeta => "{{kind}}, {{source}}, {{when}}",
        BrainWords::Named => "{{what}} : {{name}}",
        BrainWords::FailNoInstance => "Aucune instance dotée du Brain n'est connectée",
        BrainWords::FailUnconfirmed => "L'instance n'a pas encore confirmé son Brain",
        BrainWords::FailDisabled => "Le Brain est désactivé sur cette instance",
        BrainWords::FailNotFound => "Ce fait ou cette proposition ne vous est plus visible",
        BrainWords::FailForbidden => "Votre compte ne peut pas faire cela sur cette instance",
        BrainWords::FailTombstoned => {
            "Ce fait a été effacé et ne peut pas être enregistré à nouveau"
        },
        BrainWords::FailConflict => "Cette proposition a changé entre-temps",
        BrainWords::FailInvalid => "L'instance n'a pas accepté cette demande",
        BrainWords::FailSignedOut => "Votre connexion a expiré",
        BrainWords::FailRateLimited => "L'instance est occupée",
        BrainWords::FailUnreachable => "L'instance est injoignable",
        BrainWords::FailUnexpected => {
            "L'instance a répondu d'une façon que cette application ne comprend pas"
        },
        BrainWords::NextSignedOut => "Reconnectez-vous, puis réessayez.",
        BrainWords::NextRefresh => "Actualisez la liste.",
        BrainWords::NextConflict => "Actualisez, puis décidez à nouveau.",
        BrainWords::NextTurnOn => "Demandez à un administrateur de l'activer.",
        BrainWords::NextInvalid => "Essayez autrement ou demandez à un administrateur.",
        BrainWords::NextMoment => "Réessayez dans un instant.",
        BrainWords::Entered => "Saisi à la main",
        BrainWords::FromSession => "D'une session",
        BrainWords::FromDocument => "D'un document",
        BrainWords::FromComment => "D'un commentaire",
        BrainWords::FromRun => "D'une exécution d'agent",
        BrainWords::AcrossSessions => "Vu dans plusieurs sessions",
        BrainWords::FromSystem => "De {{system}}",
        BrainWords::CmdToggleFilter => "Activer ou désactiver ce filtre",
        BrainWords::CmdClearFilters => "Effacer les filtres du Brain",
        BrainWords::CmdReload => "Recharger le Brain",
        BrainWords::CmdOpenInstance => "Ouvrir les réglages de l'instance",
        BrainWords::CmdAsk => "Demander l'accès au Brain",
        BrainWords::OpenFact => "Ouvrir le fait",
        BrainWords::Confirm => "Confirmer",
        BrainWords::Confirming => "Confirmation en cours",
        BrainWords::Remove => "Retirer",
        BrainWords::Removing => "Retrait en cours",
        BrainWords::RemoveAsk => "Retirer ce fait du Brain ? Il ne sera plus rappelé.",
        BrainWords::Keep => "Conserver",
        BrainWords::Pin => "Épingler",
        BrainWords::Unpin => "Désépingler",
        BrainWords::ChangeRefusedTitle => "Modification refusée",
        BrainWords::NextChangeRefused => "Le fait est resté tel quel ; réessayez.",
        BrainWords::View => "Affichage",
        BrainWords::Cards => "Cartes",
        BrainWords::Graph => "Graphe",
        BrainWords::GraphLabel => "Graphe de connaissances",
        BrainWords::GraphHint => {
            "Les faits entourent leur sujet ; les lignes les relient à leurs thèmes et une ligne en pointillés relie les faits issus d'une même source."
        },
        BrainWords::CmdConfirm => "Confirmer ce fait",
        BrainWords::CmdPin => "Épingler ou désépingler ce fait",
        BrainWords::CmdRemove => "Retirer ce fait",
        BrainWords::CmdRemoveYes => "Retirer le fait qui le demande",
        BrainWords::CmdKeep => "Conserver le fait",
        BrainWords::CmdShowCards => "Afficher le Brain en cartes",
        BrainWords::CmdShowGraph => "Afficher le Brain en graphe",
        BrainWords::CmdClearGraph => "Effacer la sélection du graphe",
    }
}
