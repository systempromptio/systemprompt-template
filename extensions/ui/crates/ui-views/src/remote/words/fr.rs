//! The remote control page's words in French.

use super::RemoteWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: RemoteWords) -> &'static str {
    match key {
        RemoteWords::Title => "Contrôle à distance",
        RemoteWords::Description => {
            "Utilisez l'application depuis votre téléphone. Le téléphone parle à cet ordinateur par votre instance, chiffré de bout en bout : l'instance ne transmet que ce qu'elle ne peut pas lire."
        },
        RemoteWords::Loading => "Chargement du contrôle à distance",
        RemoteWords::Unavailable => {
            "Le contrôle à distance est indisponible pour le moment : {{reason}}"
        },
        RemoteWords::Offline => {
            "Vous êtes hors ligne : le contrôle à distance revient à la reconnexion."
        },
        RemoteWords::ToggleTitle => "Autoriser les téléphones associés à se connecter",
        RemoteWords::ToggleOff => {
            "Désactivé par défaut. Tant qu'il est activé, l'application garde une connexion sortante vers l'instance active."
        },
        RemoteWords::ToggleOn => {
            "Activé. Un téléphone associé peut joindre cet ordinateur tant que l'application est ouverte."
        },
        RemoteWords::ConfirmTitle => "Activer le contrôle à distance ?",
        RemoteWords::ConfirmText => {
            "Un téléphone associé peut lire et écrire vos sessions, envoyer des instructions, changer d'agent et de modèle, et répondre aux demandes d'autorisation et aux questions, comme s'il était cet ordinateur. Il ne peut pas ouvrir de terminal, lancer de commandes ni écrire de fichiers directement. Vous pouvez révoquer un téléphone à tout moment."
        },
        RemoteWords::ConfirmOn => "Activer",
        RemoteWords::Cancel => "Annuler",
        RemoteWords::RelayTitle => "Connexion",
        RemoteWords::RelayOff => "Désactivé",
        RemoteWords::RelayIdle => "En attente d'une instance active connectée",
        RemoteWords::RelayConnecting => "Connexion à {{instance}}…",
        RemoteWords::RelayConnected => "Connecté par {{instance}}",
        RemoteWords::RelayUnreachable => {
            "Impossible de joindre le relais de {{instance}} ; nouvelle tentative"
        },
        RemoteWords::RelayRefused => {
            "{{instance}} a refusé le contrôle à distance ; nouvelle tentative"
        },
        RemoteWords::RelayInsecure => "Le stockage sécurisé de cet appareil est verrouillé",
        RemoteWords::RelayNotOffered => "{{instance}} ne propose pas le contrôle à distance.",
        RemoteWords::ReasonNoRelay => "Cette instance n'exécute aucun relais.",
        RemoteWords::ReasonPolicy => "Votre organisation l'a désactivé.",
        RemoteWords::ReasonSignedOut => "Connectez-vous à l'instance pour l'utiliser.",
        RemoteWords::Retry => "Réessayer",
        RemoteWords::Pair => "Associer un téléphone",
        RemoteWords::PairText => {
            "Scannez ce code avec l'application sur votre téléphone, connectée à {{instance}}, ou tapez le code sous Saisir le code manuellement. Il ne fonctionne qu'une fois."
        },
        RemoteWords::PairQr => "Code d'association",
        RemoteWords::PairCode => "Code à saisir : {{code}}",
        RemoteWords::PairCodeTitle => "Code à saisir",
        RemoteWords::PairExpires => "Cesse de fonctionner dans {{time}}",
        RemoteWords::PairExpired => "Ce code a expiré. Créez-en un nouveau.",
        RemoteWords::PairRefresh => "Nouveau code",
        RemoteWords::PairCreating => "Création d'un code d'association",
        RemoteWords::PairFailed => {
            "L'application n'a pas pu créer de code d'association : {{reason}}"
        },
        RemoteWords::PairRefused => "{{instance}} ne vous permet pas d'associer des téléphones.",
        RemoteWords::PairClose => "Terminé",
        RemoteWords::PairCopy => "Copier le code",
        RemoteWords::PairCopied => "Copié",
        RemoteWords::PairSteps => "Sur votre téléphone",
        RemoteWords::PairStepOpen => "1. Ouvrez l'application et connectez-vous à {{instance}}.",
        RemoteWords::PairStepScan => "2. Choisissez Associer à un ordinateur et scannez le code.",
        RemoteWords::PairStepCompare => {
            "3. Vérifiez que le téléphone affiche la clé de cet ordinateur ci-dessous."
        },
        RemoteWords::DevicesTitle => "Téléphones associés",
        RemoteWords::DevicesEmpty => "Aucun téléphone n'est encore associé à cet ordinateur.",
        RemoteWords::Online => "Connecté",
        RemoteWords::OfflineDevice => "Non connecté",
        RemoteWords::LastSeen => "Vu pour la dernière fois {{time}}",
        RemoteWords::NeverSeen => "Pas vu depuis l'association",
        RemoteWords::Paired => "Associé {{time}}",
        RemoteWords::Ios => "iPhone",
        RemoteWords::Android => "Android",
        RemoteWords::OtherPlatform => "Téléphone",
        RemoteWords::Rename => "Renommer",
        RemoteWords::RenameField => "Nom de {{name}}",
        RemoteWords::RenameSave => "Enregistrer",
        RemoteWords::RenameEmpty => "Donnez un nom au téléphone.",
        RemoteWords::Revoke => "Révoquer",
        RemoteWords::RevokeTitle => "Révoquer {{name}} ?",
        RemoteWords::RevokeText => {
            "Le téléphone est déconnecté aussitôt et doit être associé de nouveau pour se connecter."
        },
        RemoteWords::RevokeAll => "Tout révoquer",
        RemoteWords::RevokeAllTitle => "Révoquer tous les téléphones ?",
        RemoteWords::RevokeAllText => {
            "Les {{count}} téléphones sont déconnectés aussitôt et doivent être associés de nouveau pour se connecter."
        },
        RemoteWords::SecurityTitle => "Sécurité",
        RemoteWords::Fingerprint => "Clé de cet ordinateur : {{fingerprint}}",
        RemoteWords::FingerprintHint => {
            "Lors de l'association, le téléphone affiche la même clé. Si elle diffère, arrêtez et n'associez pas."
        },
        RemoteWords::CanDo => {
            "Un téléphone peut lire et écrire vos sessions, envoyer des instructions, changer d'agent et de modèle, et répondre aux demandes d'autorisation et aux questions."
        },
        RemoteWords::CannotDo => {
            "Il ne peut pas ouvrir de terminal, lancer de commandes ni écrire de fichiers directement."
        },
        RemoteWords::KeyChangedTitle => "La clé de {{name}} a changé",
        RemoteWords::KeyChangedText => {
            "Le téléphone ne prouve plus qu'il est celui que vous avez associé ; il ne peut donc pas se connecter. Révoquez-le et associez-le à nouveau si vous l'avez réinitialisé vous-même."
        },
        RemoteWords::KeyChangedAck => "J'ai compris",
        RemoteWords::LiveTitle => "Un téléphone pilote une session",
        RemoteWords::LiveOne => "{{name}} pilote {{session}}",
        RemoteWords::LiveOpen => "Ouvrir la session",
        RemoteWords::StopSharing => "Arrêter le partage",
        RemoteWords::CmdToggle => "Activer ou désactiver le contrôle à distance",
        RemoteWords::CmdConfirm => "Confirmer l'activation du contrôle à distance",
        RemoteWords::CmdCancel => "Annuler la question du contrôle à distance",
        RemoteWords::CmdRetry => "Reconnecter le contrôle à distance",
        RemoteWords::CmdRefresh => "Créer un nouveau code d'association",
        RemoteWords::CmdClosePairing => "Fermer le code d'association",
        RemoteWords::CmdCopy => "Copier le code d'association",
        RemoteWords::CmdRename => "Renommer le téléphone",
        RemoteWords::CmdSaveRename => "Enregistrer le nom du téléphone",
        RemoteWords::CmdCancelRename => "Annuler le renommage",
        RemoteWords::CmdRevoke => "Révoquer le téléphone",
        RemoteWords::CmdRevokeAll => "Révoquer tous les téléphones",
        RemoteWords::CmdConfirmRevoke => "Confirmer la révocation",
        RemoteWords::CmdCancelRevoke => "Garder le téléphone",
        RemoteWords::CmdAcknowledge => "Ignorer l'alerte de clé",
        RemoteWords::CmdOpenShared => "Ouvrir la session partagée",
        RemoteWords::CmdStopSharing => "Arrêter de partager la session",
        RemoteWords::PairTextUnnamed => {
            "Scannez ce code avec l'application sur votre téléphone, connectée à votre instance, ou tapez le code sous Saisir le code manuellement. Il ne fonctionne qu'une fois."
        },
        RemoteWords::PairStepOpenUnnamed => {
            "1. Ouvrez l'application et connectez-vous à votre instance."
        },
        RemoteWords::RelayConnectingUnnamed => "Connexion à votre instance…",
        RemoteWords::RelayConnectedUnnamed => "Connecté par votre instance",
        RemoteWords::RelayNotOfferedUnnamed => {
            "Cette instance ne propose pas le contrôle à distance."
        },
        RemoteWords::PairRefusedUnnamed => {
            "Cette instance ne vous permet pas d'associer des téléphones."
        },
        RemoteWords::RelayUnreachableUnnamed => {
            "Le relais de votre instance est injoignable ; nouvelle tentative"
        },
        RemoteWords::RelayRefusedUnnamed => {
            "Votre instance a refusé le contrôle à distance ; nouvelle tentative"
        },
        RemoteWords::UnavailableTitle => "Le contrôle à distance est indisponible pour le moment",
        RemoteWords::PairNeedsRelay => {
            "L'association s'ouvre une fois le contrôle à distance connecté à votre instance."
        },
        RemoteWords::DevicesEmptyTitle => "Aucun téléphone associé",
        RemoteWords::LogTitle => "Journal des connexions",
        RemoteWords::LogEmptyTitle => "Aucune connexion pour l’instant",
        RemoteWords::LogEmpty => {
            "Chaque fois qu’un téléphone associé se connecte, se déconnecte ou est refusé, c’est noté ici."
        },
        RemoteWords::LogMore => "Afficher plus",
        RemoteWords::CmdShowMoreLog => "Afficher tout le journal des connexions",
        RemoteWords::LogPaired => "{{name}} associé",
        RemoteWords::LogConnected => "{{name}} s’est connecté",
        RemoteWords::LogDisconnected => "{{name}} s’est déconnecté",
        RemoteWords::LogRevoked => "{{name}} révoqué",
        RemoteWords::LogRefused => "{{name}} refusé",
        RemoteWords::LogOnce => "{{line}}, {{at}}",
        RemoteWords::LogTimes => "{{line}} {{count}} fois, {{from}} – {{to}}",
        RemoteWords::LogStamp => "{{date}} {{time}}",
        RemoteWords::LogAm => "AM",
        RemoteWords::LogPm => "PM",
        RemoteWords::IndicatorOne => "{{name}} est connecté",
        RemoteWords::IndicatorMany => "{{count}} téléphones sont connectés",
    }
}
