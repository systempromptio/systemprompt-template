//! The sign-in card's lapse and refusal words in French.

use super::PhoneSignInWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: PhoneSignInWords) -> &'static str {
    match key {
        PhoneSignInWords::LapsedTitle => "La session a pris fin",
        PhoneSignInWords::LapsedBody => {
            "{{instance}} a mis fin à la connexion de ce téléphone. Reconnectez-vous pour continuer."
        },
        PhoneSignInWords::SignInAgain => "Se reconnecter",
        PhoneSignInWords::OtherInstance => "Utiliser une autre instance",
        PhoneSignInWords::DeniedTitle => "Ce compte ne peut pas se connecter ici",
        PhoneSignInWords::DeniedBody => {
            "{{instance}} a refusé la connexion. Demandez l'accès à votre administrateur."
        },
        PhoneSignInWords::SignIn => "Se connecter",
        PhoneSignInWords::TypeAddress => "Saisissez l'adresse de l'instance de votre organisation.",
        PhoneSignInWords::InstanceAddress => "Adresse de l'instance",
        PhoneSignInWords::Continue => "Continuer",
        PhoneSignInWords::Managed => {
            "Votre organisation gère ce téléphone. Il se connecte à {{address}}."
        },
        PhoneSignInWords::Stopped => "Connexion interrompue",
        PhoneSignInWords::PairingCode => "Code d'appairage",
        PhoneSignInWords::TypeCodeInstead => "Saisir le code à la place",
        PhoneSignInWords::EnterPairingCode => "Saisissez le code d'appairage",
        PhoneSignInWords::CameraReason => {
            "L'appareil photo lit le code affiché par votre ordinateur. Rien d'autre de ce qu'il voit n'est conservé."
        },
        PhoneSignInWords::UseCamera => "Utiliser l'appareil photo",
        PhoneSignInWords::PointCamera => {
            "Dirigez l'appareil photo vers le code affiché sur votre ordinateur."
        },
        PhoneSignInWords::Scanning => "Lecture en cours",
        PhoneSignInWords::CameraOff => "L'appareil photo est désactivé pour cette app",
        PhoneSignInWords::TypeShownCode => "Saisissez plutôt le code affiché par votre ordinateur.",
        PhoneSignInWords::Back => "Retour",
        PhoneSignInWords::OpenDevices => {
            "Sur votre ordinateur, ouvrez Appareils sur l'instance, puis saisissez ou scannez le code affiché."
        },
        PhoneSignInWords::ScanCode => "Scanner le code",
        PhoneSignInWords::ContinueInBrowser => "Continuer dans le navigateur",
        PhoneSignInWords::UsePairingCode => "Utiliser un code d'appairage",
        PhoneSignInWords::SignInTo => "Se connecter à {{instance}}",
        PhoneSignInWords::ChooseHow => "Choisissez comment vous connecter.",
        PhoneSignInWords::FinishInBrowser => "Terminez dans le navigateur",
        PhoneSignInWords::BrowserBody => {
            "Connectez-vous à {{instance}} dans la feuille du navigateur. Cet écran reprend à son retour."
        },
        PhoneSignInWords::WaitingBrowser => "En attente du navigateur",
        PhoneSignInWords::OpenBrowserAgain => "Rouvrir le navigateur",
        PhoneSignInWords::SigningInAgain => "Reconnexion en cours",
        PhoneSignInWords::RestoringBody => {
            "Ouverture de la connexion à {{instance}} que ce téléphone conserve."
        },
        PhoneSignInWords::Restoring => "Restauration de la connexion",
        PhoneSignInWords::SignOut => "Se déconnecter",
        PhoneSignInWords::NotSecureTitle => "Cette adresse n'est pas sécurisée",
        PhoneSignInWords::NotSecureBody => {
            "{{address}} utilise HTTP en clair, ce que cette app n'autorise pas. Utilisez l'adresse https de l'instance."
        },
        PhoneSignInWords::OtherAddress => "Utiliser une autre adresse",
        PhoneSignInWords::CertificateTitle => "Le certificat de l'instance a été refusé",
        PhoneSignInWords::CertificateBody => {
            "Ce téléphone ne fait pas confiance au certificat présenté par {{address}}. Contactez votre administrateur, puis réessayez."
        },
        PhoneSignInWords::TryAgain => "Réessayer",
        PhoneSignInWords::TooOld => {
            "Cette app est trop ancienne pour l'instance. Mettez l'app à jour, puis connectez-vous."
        },
        PhoneSignInWords::Missing => {
            "Cette app n'a pas ce dont l'instance a besoin sur le téléphone : {{missing}}. Mettez l'app à jour, puis connectez-vous."
        },
        PhoneSignInWords::CannotSignInHere => "Cette app ne peut pas se connecter ici",
        PhoneSignInWords::WorkspaceNotLoaded => "Votre espace de travail ne s'est pas chargé",
        PhoneSignInWords::FirstSyncFailed => "La première synchronisation a échoué",
        PhoneSignInWords::NotAvailable => "La connexion n'est pas disponible",
        PhoneSignInWords::PhoneCannot => "Ce téléphone ne peut pas se connecter",
        PhoneSignInWords::AskOrSupported => {
            "Contactez votre administrateur ou utilisez un appareil pris en charge."
        },
        PhoneSignInWords::GettingWorkspace => "Récupération de votre espace de travail",
        PhoneSignInWords::ReadingAllowed => {
            "Lecture de ce que cette instance vous permet de faire sur le téléphone."
        },
        PhoneSignInWords::Syncing => "Synchronisation",
        PhoneSignInWords::Dismiss => "Ignorer",
        PhoneSignInWords::TrustTitle => "Faire confiance à cette instance",
        PhoneSignInWords::KeyChanged => "La clé de l'instance a changé",
        PhoneSignInWords::KeyChangedCause => {
            "La clé de signature de cette instance a changé, ce qui peut signifier que l'instance a été réinstallée ou que quelque chose l'intercepte."
        },
        PhoneSignInWords::KeyChangedNext => {
            "Ne lui faites confiance que si votre administrateur confirme que la clé a été remplacée."
        },
        PhoneSignInWords::OfferedKey => "Clé proposée",
        PhoneSignInWords::TrustedKey => "Clé de confiance",
        PhoneSignInWords::KeyBody => {
            "{{instance}} signe avec cette clé la politique qu'elle envoie. Faites-lui confiance si elle correspond à l'empreinte fournie par votre administrateur."
        },
        PhoneSignInWords::Trust => "Faire confiance",
        PhoneSignInWords::Cancel => "Annuler",
        PhoneSignInWords::TrustNewKey => "Faire confiance à la nouvelle clé",
        PhoneSignInWords::UpdateTitle => "Mettez cette app à jour pour vous connecter",
        PhoneSignInWords::ThisApp => "Cette app",
        PhoneSignInWords::Accepts => "L'instance accepte",
        PhoneSignInWords::GetUpdate => "Obtenir la mise à jour",
        PhoneSignInWords::AskForUpdate => "Demandez la mise à jour à votre administrateur.",
        PhoneSignInWords::CheckAgain => "Vérifier à nouveau",
        PhoneSignInWords::UpdateBodyUnnamed => {
            "Cette instance nécessite une version plus récente de cette app."
        },
        PhoneSignInWords::UpdateBody => {
            "{{instance}} nécessite une version plus récente de cette app."
        },
        PhoneSignInWords::OrLater => "{{floor}} ou ultérieure",
        PhoneSignInWords::NamedValue => "{{name}} : {{value}}",
    }
}
