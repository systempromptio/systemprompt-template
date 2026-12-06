//! The instances views' words in French.

use super::AccountsWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: AccountsWords) -> &'static str {
    match key {
        AccountsWords::ActionFailed => "Cela n'a pas fonctionné. {{cause}}",
        AccountsWords::Active => "Active",
        AccountsWords::Add | AccountsWords::AddTitle | AccountsWords::CmdAdd => {
            "Ajouter une instance"
        },
        AccountsWords::AddBody => {
            "Saisissez l'adresse de l'instance. Elle rejoint votre liste une fois connecté ; vous choisissez quand l'activer."
        },
        AccountsWords::Cancel => "Annuler",
        AccountsWords::Connect | AccountsWords::PillSignIn | AccountsWords::SignIn => {
            "Se connecter"
        },
        AccountsWords::Description => {
            "Vos skills, agents, serveurs et règles viennent de l'instance active. Connectez-vous à autant d'instances que nécessaire ; une seule est active à la fois."
        },
        AccountsWords::Dismiss => "Ignorer",
        AccountsWords::Empty => "Aucune instance pour l'instant. Ajoutez-en une pour commencer.",
        AccountsWords::ExpiryTitle => "Votre session se termine bientôt",
        AccountsWords::ExpiryBody => {
            "Les discussions et le Drive peuvent agir en votre nom jusqu'à {{time}}. Renouvelez maintenant pour qu'ils ne s'arrêtent pas."
        },
        AccountsWords::LapseExpired => "Votre connexion a expiré",
        AccountsWords::LapseRevoked => "L'instance n'accepte plus cette connexion",
        AccountsWords::LapseRefused => "L'instance a refusé la connexion",
        AccountsWords::LapseSessionEnded => "Votre session a expiré",
        AccountsWords::List | AccountsWords::PillMenu | AccountsWords::Title => "Instances",
        AccountsWords::MakeActive => "Rendre active",
        AccountsWords::Manage => "Gérer les instances",
        AccountsWords::NotNow => "Plus tard",
        AccountsWords::NoticeRegion => "Connexion requise",
        AccountsWords::NoticeExpired => "Votre connexion à {{label}} a expiré.",
        AccountsWords::NoticeRevoked => "{{label}} n'accepte plus la connexion de cet ordinateur.",
        AccountsWords::NoticeRefused => "{{label}} a refusé votre connexion.",
        AccountsWords::NoticeSessionEnded => "Votre session sur {{label}} a expiré.",
        AccountsWords::NoticeBody => {
            "Les skills, agents, modèles et le Drive de {{label}} sont en pause jusqu'à ce que vous vous reconnectiez dans votre navigateur."
        },
        AccountsWords::NoticeSessionBody => {
            "Les discussions et le Drive de {{label}} attendent que vous vous reconnectiez dans votre navigateur. Les tâches planifiées continuent."
        },
        AccountsWords::Offline => {
            "Vous êtes hors ligne : l'état de chaque instance peut ne pas être à jour."
        },
        AccountsWords::OutcomeDenied => "La connexion a été refusée dans le navigateur.",
        AccountsWords::OutcomeTimedOut => "La connexion dans le navigateur a expiré. Réessayez.",
        AccountsWords::OutcomeUnreachable => {
            "Impossible de joindre l'instance. Réessayez une fois en ligne."
        },
        AccountsWords::OutcomeFailed => "La connexion n'a pas abouti. Réessayez.",
        AccountsWords::PillChecking => "Connexion",
        AccountsWords::PillConnected | AccountsWords::StatusSignedIn => "Connecté",
        AccountsWords::PillExpiring => "La session se termine bientôt",
        AccountsWords::PillLabel => "Instance {{label}} : {{status}}",
        AccountsWords::PillNone => "Aucune instance",
        AccountsWords::PillSignedOut | AccountsWords::StatusSignedOut => "Déconnecté",
        AccountsWords::PillTooOld => "Mise à jour requise",
        AccountsWords::PillUnreachable => "Injoignable",
        AccountsWords::ProbeChecking => "Vérification de l'instance…",
        AccountsWords::ProbeConnecting | AccountsWords::Waiting => {
            "Terminez la connexion dans votre navigateur."
        },
        AccountsWords::ProbeFound => "{{host}} trouvée. Connectez-vous pour l'ajouter.",
        AccountsWords::ProbeRefused => "L'instance a refusé cet appareil.",
        AccountsWords::ProbeUnreachable => {
            "Impossible de joindre cette adresse. Vérifiez-la ainsi que votre connexion."
        },
        AccountsWords::Recheck | AccountsWords::Retry => "Réessayer",
        AccountsWords::Remove => "Retirer",
        AccountsWords::RemoveTitle => "Retirer {{label}} ?",
        AccountsWords::RemoveBody => {
            "Cet appareil oublie l'instance et sa connexion. Vous pourrez l'ajouter de nouveau plus tard."
        },
        AccountsWords::Rename => "Renommer",
        AccountsWords::RenameEmpty => "Donnez un nom à l'instance.",
        AccountsWords::RenameField => "Nom de l'instance",
        AccountsWords::RenameTaken => "Une autre instance porte déjà ce nom.",
        AccountsWords::Renew => "Renouveler",
        AccountsWords::RowMenu => "Plus d'options pour {{label}}",
        AccountsWords::MoveUp => "Monter",
        AccountsWords::MoveDown => "Descendre",
        AccountsWords::RowMeta => "{{host}} · {{status}}",
        AccountsWords::Save => "Enregistrer",
        AccountsWords::SignInAgain => "Se reconnecter",
        AccountsWords::StatusChecking => "Vérification…",
        AccountsWords::StatusPersonExpired => {
            "Votre session a expiré. Les tâches planifiées continuent."
        },
        AccountsWords::StatusSignedInAs => "Connecté en tant que {{user}}",
        AccountsWords::StatusTooOld => {
            "La version {{version}} est trop ancienne : cette application exige {{needs}} ou plus"
        },
        AccountsWords::StatusUnreachable => "Impossible de joindre l'instance",
        AccountsWords::SwitchInstance => "Changer d'instance",
        AccountsWords::SwitchTo => "Passer à {{label}}",
        AccountsWords::Unavailable => "Les instances sont indisponibles pour le moment",
        AccountsWords::UrlField => "Adresse de l'instance",
        AccountsWords::UrlHint => "Par exemple https://acme.systemprompt.io",
        AccountsWords::UrlPlaceholder => "https://",
        AccountsWords::UrlInsecure => "Utilisez https : http simple est réservé à cet ordinateur.",
        AccountsWords::UrlKnown => "Cette instance est déjà dans votre liste.",
        AccountsWords::UrlMalformed => "Cela ne ressemble pas à une adresse.",
        AccountsWords::Working => "En cours…",
        AccountsWords::CmdCloseAdd => "Fermer l'ajout d'instance",
        AccountsWords::CmdCheckUrl => "Vérifier l'adresse",
        AccountsWords::CmdConnect => "Se connecter à la nouvelle instance",
        AccountsWords::CmdActivate => "Rendre l'instance active",
        AccountsWords::CmdSignInAgain => "Se reconnecter à l'instance",
        AccountsWords::CmdCancelSignIn => "Annuler la connexion",
        AccountsWords::CmdRecheck => "Revérifier l'instance",
        AccountsWords::CmdRename => "Renommer l'instance",
        AccountsWords::CmdSaveRename => "Enregistrer le nom",
        AccountsWords::CmdCancelRename => "Annuler le renommage",
        AccountsWords::CmdMoveUp => "Monter l'instance",
        AccountsWords::CmdMoveDown => "Descendre l'instance",
        AccountsWords::CmdMenu => "Actions de l'instance",
        AccountsWords::CmdCloseMenu => "Fermer les actions",
        AccountsWords::CmdRemove => "Retirer l'instance",
        AccountsWords::CmdConfirmRemove => "Confirmer le retrait",
        AccountsWords::CmdCancelRemove => "Garder l'instance",
        AccountsWords::CmdRetry => "Recharger les instances",
        AccountsWords::CmdAsk => "Demander l'accès aux instances",
        AccountsWords::CmdPill => "Afficher le menu des instances",
        AccountsWords::CmdClosePill => "Fermer le menu des instances",
        AccountsWords::CmdInstances => "Ouvrir les instances",
        AccountsWords::CmdDismiss => "Ignorer l'avis de connexion",
        AccountsWords::CmdRenew => "Renouveler la session",
        AccountsWords::CmdNotNow => "Me le rappeler plus tard",
        AccountsWords::EmptyTitle => "Aucune instance pour l'instant",
        AccountsWords::LineSynced => "{{status}} · {{synced}}",
        AccountsWords::SyncedJustNow => "Synchronisée à l’instant",
        AccountsWords::SyncedMinutes => "Synchronisée il y a {{count}} min",
        AccountsWords::SyncedHours => "Synchronisée il y a {{count}} h",
        AccountsWords::SyncedAt => "Synchronisée à {{time}}",
    }
}
