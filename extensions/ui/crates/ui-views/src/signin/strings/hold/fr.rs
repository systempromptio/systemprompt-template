//! The sign-in holds' words and the flow's command names in French.

use super::HoldWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: HoldWords) -> &'static str {
    match key {
        HoldWords::CmdBegin => "Commencer la connexion",
        HoldWords::CmdSubmit => "Vérifier l'adresse de l'instance",
        HoldWords::CmdChoose => "Se connecter à l'instance sélectionnée",
        HoldWords::CmdBrowser => "Ouvrir la page de connexion",
        HoldWords::CmdCopy => "Copier le code de connexion",
        HoldWords::CmdBack => "Revenir une étape en arrière",
        HoldWords::CmdRetry => "Réessayer de se connecter",
        HoldWords::CmdContinue => "Ouvrir l'application",
        HoldWords::CmdChooseBrowser => "Se connecter avec le navigateur",
        HoldWords::CmdChoosePasskey => "Se connecter avec une clé d'accès",
        HoldWords::CmdChoosePairing => "Se connecter avec un code d'association",
        HoldWords::CmdScan => "Scanner le code d'association",
        HoldWords::CmdType => "Saisir le code d'association",
        HoldWords::CmdSubmitCode => "Vérifier le code d'association",
        HoldWords::CmdTrust => "Faire confiance à la clé de l'instance",
        HoldWords::CmdSignOut => "Se déconnecter",
        HoldWords::CmdUpdate => "Obtenir la mise à jour de l'application",
        HoldWords::CmdCancel => "Annuler la connexion dans le navigateur",
        HoldWords::CmdFinish => "Terminer avec cette instance",
        HoldWords::Managed => "L'instance de votre organisation",
        HoldWords::ManagedBody => {
            "Votre organisation gère cet appareil et a défini l'instance à laquelle il se connecte."
        },
        HoldWords::Restoring => "Reconnexion en cours",
        HoldWords::Opening => "Ouverture de la connexion",
        HoldWords::OptionsBody => {
            "Choisissez comment vous connecter. Votre mot de passe ne passe jamais par cette application."
        },
        HoldWords::Passkey => "Utiliser une clé d'accès",
        HoldWords::Pairing => "Utiliser un code d'association",
        HoldWords::PairingTitle => "Associer ce téléphone",
        HoldWords::CameraBody => {
            "L'appareil photo lit le code d'association affiché par votre instance. Rien de ce qu'il voit n'est conservé ni envoyé."
        },
        HoldWords::Scan => "Scanner le code",
        HoldWords::ScanAgain => "Réessayer l'appareil photo",
        HoldWords::TypeCode => "Saisir le code à la place",
        HoldWords::Scanning => "L'appareil photo est ouvert",
        HoldWords::ScanningBody => {
            "Pointez-le vers le code d'association sur la page de votre instance."
        },
        HoldWords::CameraDenied => "Appareil photo non autorisé",
        HoldWords::CameraDeniedCause => {
            "Cette application n'a pas le droit d'utiliser l'appareil photo"
        },
        HoldWords::CameraDeniedNext => {
            "Autorisez l'appareil photo dans les réglages du système, ou saisissez le code."
        },
        HoldWords::CodeField => "Code d'association",
        HoldWords::CodeHint => "Le code affiché par votre instance, en lettres et en chiffres.",
        HoldWords::CheckCode => "Vérifier le code",
        HoldWords::CheckingCode => "Vérification du code",
        HoldWords::KeyTitle => "Faire confiance à cette instance",
        HoldWords::KeyChanged => "La clé de l'instance a changé",
        HoldWords::KeyChangedCause => {
            "La clé de signature de cette instance a changé, ce qui peut signifier qu'elle a été réinstallée ou que quelque chose l'intercepte"
        },
        HoldWords::KeyChangedNext => {
            "Ne lui faites confiance que si votre administrateur confirme que la clé a été remplacée."
        },
        HoldWords::Offered => "Clé proposée",
        HoldWords::Pinned => "Clé de confiance",
        HoldWords::Trust => "Faire confiance",
        HoldWords::TrustNew => "Faire confiance à la nouvelle clé",
        HoldWords::SignOut => "Se déconnecter",
        HoldWords::Sync => "Récupération de votre politique",
        HoldWords::SyncFailed => "Politique non reçue",
        HoldWords::PinUnwritable => "Clé non conservée",
        HoldWords::BuildRefused => "Il manque des fonctions à cette application",
        HoldWords::SignedOut => "Vous vous êtes déconnecté. Reconnectez-vous pour continuer.",
        HoldWords::CredentialRefused => {
            "L'instance n'accepte plus la connexion de ce téléphone. Reconnectez-vous."
        },
        HoldWords::Options => "Se connecter à {{instance}}",
        HoldWords::RestoringBody => "Restauration de votre session avec {{instance}}.",
        HoldWords::KeyBody => {
            "{{instance}} signe la politique qu'elle envoie avec cette clé. Faites-lui confiance si elle correspond à l'empreinte fournie par votre administrateur."
        },
        HoldWords::KeyLine => "{{which}} : {{fingerprint}}",
        HoldWords::Syncing => "Récupération de la politique de {{instance}} pour ce téléphone.",
        HoldWords::BuildRefusedBody => {
            "{{instance}} exige des fonctions que cette version n'inclut pas : {{missing}}"
        },
        HoldWords::BuildRefusedNext => {
            "Installez la version proposée par votre administrateur, puis connectez-vous."
        },
        HoldWords::PinUnwritableCause => {
            "Cet appareil n'a pas pu enregistrer la clé de confiance dans son coffre sécurisé"
        },
        HoldWords::PinUnwritableNext => {
            "Déverrouillez ou activez le coffre sécurisé, puis réessayez."
        },
        HoldWords::SyncUnreachable => "L'instance n'a pas répondu",
        HoldWords::SyncUnreachableNext => "Vérifiez votre connexion, puis réessayez.",
        HoldWords::SyncBadSignature => {
            "La signature de la politique ne correspond pas à la clé de confiance"
        },
        HoldWords::SyncBadSignatureNext => {
            "Réessayez ; en cas de nouvel échec, contactez votre administrateur."
        },
        HoldWords::SyncIncompatible => {
            "La politique est dans un format que cette application ne sait pas lire"
        },
        HoldWords::SyncIncompatibleNext => "Mettez à jour l'application, puis réessayez.",
        HoldWords::SyncRefused => "L'instance a refusé la demande de ce téléphone",
        HoldWords::SyncRefusedNext => {
            "Déconnectez-vous puis reconnectez-vous, ou contactez votre administrateur."
        },
        HoldWords::SyncService => "L'instance n'a pas pu indiquer les fonctions qu'elle accepte",
        HoldWords::SyncServiceNext => "Réessayez dans un instant.",
        HoldWords::SyncPinUnreadable => {
            "La clé de confiance n'a pas pu être lue dans le coffre sécurisé"
        },
        HoldWords::SyncPinUnreadableNext => "Déverrouillez l'appareil, puis réessayez.",
        HoldWords::PairingWrong => "L'instance ne connaît pas ce code. Vérifiez-le et réessayez.",
        HoldWords::PairingExpired => "Ce code a expiré. Demandez-en un nouveau à votre instance.",
        HoldWords::PairingWaitOne => {
            "Trop de tentatives. Attendez {{count}} seconde, puis réessayez."
        },
        HoldWords::PairingWaitOther => {
            "Trop de tentatives. Attendez {{count}} secondes, puis réessayez."
        },
        HoldWords::PairingWaitMinute => "Trop de tentatives. Attendez une minute, puis réessayez.",
    }
}
