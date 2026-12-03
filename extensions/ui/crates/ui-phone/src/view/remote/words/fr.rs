//! The remote pages' words in French.

use super::PhoneRemoteWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[expect(
    clippy::match_same_arms,
    reason = "two keys say the same word in this language"
)]
#[must_use]
pub(super) const fn text(key: PhoneRemoteWords) -> &'static str {
    match key {
        PhoneRemoteWords::Title => "Contrôle à distance",
        PhoneRemoteWords::PairTitle => "Associer un ordinateur",
        PhoneRemoteWords::PairLead => {
            "Sur l'ordinateur, ouvrez Contrôle à distance et choisissez Associer un téléphone. Scannez le code affiché ou collez-le ici."
        },
        PhoneRemoteWords::Scan => "Scanner le code",
        PhoneRemoteWords::CodeLabel => "Code d'association",
        PhoneRemoteWords::CodePlaceholder => "Collez le code de l'ordinateur",
        PhoneRemoteWords::ReadCode => "Utiliser ce code",
        PhoneRemoteWords::Reading => "Lecture du code",
        PhoneRemoteWords::ConfirmTitle => "Est-ce votre ordinateur ?",
        PhoneRemoteWords::ConfirmLead => {
            "Vérifiez que l'ordinateur affiche la même clé avant d'associer. Le code ne sert qu'une fois et expire à {{time}}."
        },
        PhoneRemoteWords::Instance => "Instance : {{instance}}",
        PhoneRemoteWords::Fingerprint => "Clé de l'ordinateur : {{fingerprint}}",
        PhoneRemoteWords::NameLabel => "Nom de ce téléphone",
        PhoneRemoteWords::NamePlaceholder => "Mon téléphone",
        PhoneRemoteWords::Pair => "Associer",
        PhoneRemoteWords::Cancel => "Annuler",
        PhoneRemoteWords::Pairing => "Association en cours",
        PhoneRemoteWords::FailedTitle => "Association impossible",
        PhoneRemoteWords::Expired => "Ce code a expiré. Créez-en un nouveau sur l'ordinateur.",
        PhoneRemoteWords::AlreadyUsed => {
            "Ce code a déjà servi. Créez-en un nouveau sur l'ordinateur."
        },
        PhoneRemoteWords::WrongInstance => {
            "Ce code est pour {{found}}, mais ce téléphone est connecté à {{expected}}."
        },
        PhoneRemoteWords::RelayUnreachable => {
            "Le relais de l'instance est injoignable. Vérifiez la connexion et réessayez."
        },
        PhoneRemoteWords::Unreadable => "Ce n'est pas un code d'association.",
        PhoneRemoteWords::CameraDenied => {
            "L'appareil photo n'est pas autorisé. Saisissez le code ou autorisez l'appareil photo dans les réglages du téléphone."
        },
        PhoneRemoteWords::TryAgain => "Réessayer",
        PhoneRemoteWords::Desktops => "Ordinateurs associés",
        PhoneRemoteWords::NoDesktops => "Aucun ordinateur n'est encore associé à ce téléphone.",
        PhoneRemoteWords::Online => "Connecté",
        PhoneRemoteWords::NotOnline => "Non connecté",
        PhoneRemoteWords::LastSeen => "Vu pour la dernière fois {{time}}",
        PhoneRemoteWords::Rename => "Renommer",
        PhoneRemoteWords::RenameLabel => "Nom de l'ordinateur",
        PhoneRemoteWords::Save => "Enregistrer",
        PhoneRemoteWords::Unpair => "Dissocier",
        PhoneRemoteWords::UnpairTitle => "Dissocier {{name}} ?",
        PhoneRemoteWords::UnpairLead => {
            "L'ordinateur est déconnecté aussitôt et ce téléphone devra être associé de nouveau pour y accéder."
        },
        PhoneRemoteWords::Keep => "Conserver",
        PhoneRemoteWords::Loading => "Chargement",
        PhoneRemoteWords::Offline => "Ce téléphone est hors ligne.",
        PhoneRemoteWords::Refused => "L'instance a refusé le contrôle à distance.",
        PhoneRemoteWords::LoadFailed => "Chargement impossible : {{why}}",
        PhoneRemoteWords::Retry => "Réessayer",
        PhoneRemoteWords::Back => "Retour",
        PhoneRemoteWords::Sessions => "Sessions",
        PhoneRemoteWords::NoSessions => "Aucune session sur cet ordinateur pour l'instant.",
        PhoneRemoteWords::Connecting => "Connexion à {{name}}",
        PhoneRemoteWords::Reconnecting => "Reconnexion à {{name}}, tentative {{attempt}}",
        PhoneRemoteWords::LinkOffline => {
            "{{name}} n'est pas connecté. Ce que vous voyez peut être périmé."
        },
        PhoneRemoteWords::Gone => {
            "{{name}} est parti. Il est peut-être en veille ou a désactivé le contrôle à distance."
        },
        PhoneRemoteWords::Working => "En cours",
        PhoneRemoteWords::NeedsYou => "Attend votre réponse",
        PhoneRemoteWords::Done => "Terminé",
        PhoneRemoteWords::Error => "Erreur",
        PhoneRemoteWords::Background => "{{count}} en arrière-plan",
        PhoneRemoteWords::Updated => "{{project}}, {{time}}",
        PhoneRemoteWords::You => "Vous : {{text}}",
        PhoneRemoteWords::Thinking => "Réflexion",
        PhoneRemoteWords::Thought => "Réflexion de {{seconds}} s",
        PhoneRemoteWords::ThoughtPlain => "Réflexion",
        PhoneRemoteWords::Tools => "{{count}} appels d'outils",
        PhoneRemoteWords::ToolsRunning => "{{count}} appels d'outils, {{running}} en cours",
        PhoneRemoteWords::ToolsFailed => "{{count}} appels d'outils, {{failed}} en échec",
        PhoneRemoteWords::ToolLine => "{{name}} : {{label}}, {{status}}",
        PhoneRemoteWords::ToolRunning => "en cours",
        PhoneRemoteWords::ToolDone => "terminé",
        PhoneRemoteWords::ToolError => "en échec",
        PhoneRemoteWords::Question => "L'agent demande",
        PhoneRemoteWords::ReplyLabel => "Votre réponse",
        PhoneRemoteWords::ReplyPlaceholder => "Saisissez une réponse",
        PhoneRemoteWords::Answer => "Répondre",
        PhoneRemoteWords::Dismiss => "Ignorer",
        PhoneRemoteWords::Answered => "Répondu",
        PhoneRemoteWords::Permission => "Autorisation requise : {{action}}",
        PhoneRemoteWords::Approve => "Approuver",
        PhoneRemoteWords::Deny => "Refuser",
        PhoneRemoteWords::Interrupted => "Arrêté",
        PhoneRemoteWords::TurnFailed => "Ce tour a échoué",
        PhoneRemoteWords::Composer => "Message à l'ordinateur",
        PhoneRemoteWords::ComposerPlaceholder => "Demandez à l'agent de l'ordinateur",
        PhoneRemoteWords::Stop => "Arrêter",
        PhoneRemoteWords::Opening => "Ouverture de la session",
        PhoneRemoteWords::Empty => "Rien dans cette session pour l'instant.",
        PhoneRemoteWords::RenameUnoffered => {
            "L'ordinateur garde le nom qu'il a choisi. Le renommer depuis le téléphone n'est pas encore proposé."
        },
        PhoneRemoteWords::Revoked => {
            "{{name}} a dissocié ce téléphone. Associez-le de nouveau avec un nouveau code."
        },
        PhoneRemoteWords::KeyChanged => {
            "{{name}} a répondu avec une autre clé. Associez-le de nouveau avec un nouveau code pour lui faire confiance."
        },
        PhoneRemoteWords::NotPaired => {
            "Aucun ordinateur n'est associé, le téléphone n'a donc pas pu l'envoyer."
        },
        PhoneRemoteWords::DesktopRefused => {
            "L'ordinateur l'a refusé. La session a peut-être avancé."
        },
        PhoneRemoteWords::LinkFailed => "La liaison avec l'ordinateur a échoué avant sa réponse.",
        PhoneRemoteWords::PairAgain => "Associer de nouveau",
        PhoneRemoteWords::Unknown => "Un élément que le téléphone ne peut pas afficher : {{label}}",
    }
}
