//! The governance views' words in French.

use super::GovernanceWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: GovernanceWords) -> &'static str {
    match key {
        GovernanceWords::Line => "Gouvernance",
        GovernanceWords::Summary => {
            "Les règles en vigueur pour cette session et chaque décision prise."
        },
        GovernanceWords::Detail => "Gouvernance de cette session",
        GovernanceWords::Rules => "Règles de cette session",
        GovernanceWords::Decisions => "Décisions récentes",
        GovernanceWords::NoRules => {
            "Aucune règle personnelle ; la règle par défaut de l'instance s'applique."
        },
        GovernanceWords::NoDecisions => "Aucune décision pour l'instant.",
        GovernanceWords::AskAccess => "Demander l'accès",
        GovernanceWords::Loading => "Chargement",
        GovernanceWords::Retry => "Réessayer",
        GovernanceWords::Unavailable => "Gouvernance indisponible",
        GovernanceWords::NextLoad => "Vérifiez la connexion, puis réessayez.",
        GovernanceWords::RefusedTitle => "Bloqué par la politique",
        GovernanceWords::NextAsk => {
            "Demandez l'accès et un administrateur verra la règle et sa portée."
        },
        GovernanceWords::Covering => "Elle couvre {{scope}}.",
        GovernanceWords::Instance => "Instance",
        GovernanceWords::Stale => "Dernière mise à jour : {{when}}. {{cause}}",
        GovernanceWords::AgoNow => "à l'instant",
        GovernanceWords::AgoMinutes => "il y a {{count}} min",
        GovernanceWords::AgoHours => "il y a {{count}} h",
        GovernanceWords::AgoYesterday => "hier",
        GovernanceWords::AgoDays => "il y a {{count}} jours",
        GovernanceWords::FailUnreachable => "l'instance est injoignable",
        GovernanceWords::FailRateLimited => "l'instance a demandé de ralentir",
        GovernanceWords::FailRefused => "l'instance a refusé la connexion",
        GovernanceWords::FailKeyChanged => "la clé de signature de l'instance a changé",
        GovernanceWords::FailBadSignature => {
            "la signature de la politique n'a pas pu être vérifiée"
        },
        GovernanceWords::FailStale => "la politique est plus ancienne que celle appliquée",
        GovernanceWords::FailInvalid => "la politique n'a pas pu être lue",
        GovernanceWords::FailInsecure => "la connexion n'est pas sécurisée",
        GovernanceWords::FailService => "l'instance a rencontré un problème",
        GovernanceWords::FailHostWithheld => "l'instance ne propose pas l'application de bureau",
        GovernanceWords::FailNotEnabled => {
            "l'application de bureau n'est pas activée pour ce compte"
        },
        GovernanceWords::SignedOut => "Déconnecté",
        GovernanceWords::Inactive => "Inactif",
        GovernanceWords::NoSync => "Synchronisation désactivée",
        GovernanceWords::Waiting => "En attente de synchronisation",
        GovernanceWords::Syncing => "Synchronisation en cours",
        GovernanceWords::Synced => "Synchronisé {{when}}",
        GovernanceWords::SyncFailed => "Échec de la synchronisation {{when}}",
        GovernanceWords::SourceInstance => "Politique de l'instance",
        GovernanceWords::SourceOrganisation => "Politique de l'organisation",
        GovernanceWords::SourceUser => "Vos réglages",
        GovernanceWords::SourceProject => "Réglages du projet",
        GovernanceWords::SourceDefault => "Par défaut",
        GovernanceWords::Allow => "Autoriser",
        GovernanceWords::Ask => "Demander",
        GovernanceWords::Deny => "Refuser",
        GovernanceWords::ScopeBare => "appels à {{permission}}",
        GovernanceWords::ScopeEvery => "chaque appel à {{permission}}",
        GovernanceWords::ScopeMatching => "appels à {{permission}} correspondant à {{pattern}}",
        GovernanceWords::RuleLabel => "{{action}} : {{scope}}, selon {{source}}",
        GovernanceWords::Allowed => "Autorisé",
        GovernanceWords::Asked => "Demandé",
        GovernanceWords::Denied => "Refusé",
        GovernanceWords::PhraseInstance => "la politique de l'instance",
        GovernanceWords::PhraseOrganisation => "la politique de l'organisation",
        GovernanceWords::PhraseUser => "vos réglages",
        GovernanceWords::PhraseProject => "les réglages du projet",
        GovernanceWords::PhraseDefault => "la politique par défaut",
        GovernanceWords::Denial => "Une règle dans {{source}} bloque {{scope}}.",
        GovernanceWords::LastAllowed => "autorisé",
        GovernanceWords::LastAsked => "demandé d'abord",
        GovernanceWords::LastDenied => "refusé",
        GovernanceWords::LastDecision => "{{tool}} {{verb}}, {{when}}",
        GovernanceWords::FixSyncNow => "Synchroniser maintenant",
        GovernanceWords::FixSignIn => "Se reconnecter",
        GovernanceWords::FixReviewKey => "Vérifier la clé",
        GovernanceWords::FixAskAdministrator => "Demander à un administrateur",
        GovernanceWords::NotAdmittedHarness => {
            "Cette instance ne propose pas cette application ; un administrateur peut l'activer."
        },
        GovernanceWords::NotAdmittedExtension => {
            "Cette instance n'a pas d'extension de gouvernance ; un administrateur peut l'activer."
        },
        GovernanceWords::CmdFix => "Résoudre le problème de synchronisation",
        GovernanceWords::CmdInstance => "Afficher l'instance",
        GovernanceWords::CmdAsk => "Demander l'accès à la décision sélectionnée",
        GovernanceWords::CmdRule => "Ouvrir la règle sélectionnée",
        GovernanceWords::CmdRules => "Ouvrir les règles d'autorisation",
        GovernanceWords::CmdDecision => "Ouvrir la décision sélectionnée",
        GovernanceWords::CmdThisDecision => "Ouvrir cette décision",
        GovernanceWords::CmdRetry => "Recharger la gouvernance",
        GovernanceWords::Search => "Rechercher des décisions",
        GovernanceWords::SearchHint => "Un outil, un chemin ou une règle",
        GovernanceWords::Filters => "Afficher",
        GovernanceWords::FilterAll => "Toutes",
        GovernanceWords::FilterSession => "Cette session",
        GovernanceWords::ColOutcome => "Résultat",
        GovernanceWords::ColCall => "Appel",
        GovernanceWords::ColRule => "Règle",
        GovernanceWords::ColWhen => "Quand",
        GovernanceWords::NoMatches => "Aucune décision ne correspond.",
        GovernanceWords::CmdClearSearch => "Effacer la recherche de décisions",
        GovernanceWords::CmdShowAll => "Afficher toutes les décisions",
        GovernanceWords::CmdShowAllowed => "Afficher les décisions autorisées",
        GovernanceWords::CmdShowDenied => "Afficher les décisions refusées",
        GovernanceWords::CmdShowSession => "Afficher les décisions de cette session",
        GovernanceWords::RulesDefault => "La règle par défaut de l'instance s'applique",
        GovernanceWords::NoDecisionsLine => {
            "Chaque appel d'outil de l'agent est vérifié et listé ici."
        },
        GovernanceWords::DecisionsEmpty => "Aucune décision pour l'instant",
        GovernanceWords::SetBy => "Définie par",
        GovernanceWords::Reason => "Pourquoi",
    }
}
