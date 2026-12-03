//! The shell's words in French.

use super::ShellWords;

#[must_use]
pub(super) const fn text(key: ShellWords) -> &'static str {
    match key {
        ShellWords::NewChat => "Nouvelle discussion",
        ShellWords::ChatNotOffered => "La discussion n'est pas proposée sur cette instance.",
        ShellWords::NoAgent => "Aucun agent n'est encore disponible.",
        ShellWords::Message => "Message",
        ShellWords::Ask => "Posez une question",
        ShellWords::Listening => "Écoute en cours",
        ShellWords::Search => "Rechercher",
        ShellWords::SearchSessions => "Rechercher des sessions",
        ShellWords::Sessions => "Sessions",
        ShellWords::Today => "Aujourd'hui",
        ShellWords::Yesterday => "Hier",
        ShellWords::Earlier => "Plus tôt",
        ShellWords::Recent => "Récentes",
        ShellWords::NoSessions => "Aucune session pour le moment.",
        ShellWords::NoMatches => "Aucune session ne correspond.",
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
    }
}
