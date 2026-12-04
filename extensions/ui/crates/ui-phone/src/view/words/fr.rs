//! The shell's words in French.

use super::ShellWords;

#[must_use]
pub(super) const fn text(key: ShellWords) -> &'static str {
    match key {
        ShellWords::NewChat => "Nouvelle discussion",
        ShellWords::ChatNotOffered => "La discussion n'est pas proposée sur cette instance.",
        ShellWords::NoAgent => "Aucun agent n'est encore disponible.",
        ShellWords::Listening => "Écoute en cours",
        ShellWords::Search => "Rechercher",
        ShellWords::SearchSessions => "Rechercher des sessions",
        ShellWords::Sessions => "Sessions",
        ShellWords::Recent => "Récentes",
        ShellWords::Sections => "Sections",
        ShellWords::Settings => "Réglages",
        ShellWords::SignedIn => "Connecté",
        ShellWords::Synced => "Synchronisé",
        ShellWords::Reconnecting => "Reconnexion",
        ShellWords::Offline => "Hors ligne",
        ShellWords::NotSynced => "Non synchronisé",
        ShellWords::Hello => "Bonjour",
        ShellWords::Starting => "Démarrage",
        ShellWords::NeedsYou => "À traiter",
        ShellWords::Waiting => "{{count}} en attente",
        ShellWords::Notices => "Notifications",
        ShellWords::Inbox => "Boîte de réception",
        ShellWords::Notification => "Notification",
        ShellWords::Request => "Demande",
        ShellWords::Approvals => "Approbations",
        ShellWords::Runs => "Exécutions",
        ShellWords::Schedules => "Planifications",
        ShellWords::Governance => "Gouvernance",
        ShellWords::Documents => "Documents",
        ShellWords::Remote => "À distance",
        ShellWords::SignIn => "Se connecter",
        ShellWords::Home => "Accueil",
        ShellWords::StartRun => "Lancer une exécution",
        ShellWords::Run => "Exécution",
        ShellWords::Back => "Retour",
        ShellWords::OpenNavigation => "Ouvrir la navigation",
        ShellWords::LabelWaiting => "{{label}}, {{count}} en attente",
    }
}
