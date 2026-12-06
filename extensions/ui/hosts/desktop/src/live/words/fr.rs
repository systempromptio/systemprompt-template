//! The window's own words in French.

use super::HostWords;

#[must_use]
pub(super) const fn text(key: HostWords) -> &'static str {
    match key {
        HostWords::Palette => "Palette de commandes",
        HostWords::GroupGeneral => "Général",
        HostWords::GroupSettings => "Réglages",
        HostWords::GroupView => "Affichage",
        HostWords::ChooseModel => "Choisir le modèle",
        HostWords::SettingsSection => "Réglages : {{section}}",
        HostWords::LightScheme => "Utiliser le thème clair",
        HostWords::DarkScheme => "Utiliser le thème sombre",
        HostWords::SignOut => "Se déconnecter",
        HostWords::PaneBack => "Volet de travail : Précédent",
        HostWords::PaneForward => "Volet de travail : Suivant",
        HostWords::PaneClose => "Volet de travail : Fermer",
        HostWords::Open => "Ouvrir",
        HostWords::SendFailed => "Un message n’a pas été envoyé",
        HostWords::CompactFailed => "La session n’a pas été compactée",
        HostWords::DeleteFailed => "La session n’a pas été supprimée",
        HostWords::RevertFailed => "La session n’a pas été rétablie",
        HostWords::RestoreFailed => "La session n’a pas été restaurée",
        HostWords::RenameFailed => "La session n’a pas été renommée",
        HostWords::SignOutFailed => "La déconnexion n’a pas abouti",
        HostWords::PrefsNotSaved => "Les réglages de la fenêtre n’ont pas été enregistrés",
        HostWords::FormFailed => "Le formulaire n’a pas été envoyé",
        HostWords::LogsNotShown => "Le dossier des journaux ne s’est pas ouvert",
        HostWords::DriveConflict => "Un fichier du Drive a changé à deux endroits",
        HostWords::ConflictWords => {
            "{{path}} a changé ici et sur l’instance. L’autre copie est conservée sous {{sibling}}."
        },
        HostWords::Restart => "Redémarrer",
        HostWords::Download => "Télécharger",
        HostWords::TryAgain => "Réessayer",
        HostWords::UpToDate => "Vous êtes à jour",
        HostWords::UpdateCheckFailed => "La recherche de mises à jour n'a pas abouti",
        HostWords::UpdateDownloadFailed => "La mise à jour n'a pas été téléchargée",
        HostWords::UpdateInstallFailed => "La mise à jour n'a pas été installée",
        HostWords::VersionCurrent => "La version {{version}} de cette application est à jour.",
        HostWords::VersionReady => "La version {{version}} est prête",
        HostWords::VersionAvailable => "La version {{version}} est disponible",
        HostWords::UpdatedTo => "Mis à jour vers {{version}}",
        HostWords::TrayShow => "Afficher {{app}}",
        HostWords::TrayNewSession => "Nouvelle session",
        HostWords::TrayQuit => "Quitter {{app}}",
        HostWords::TrayRunningOne => "{{count}} session en cours",
        HostWords::TrayRunningOther => "{{count}} sessions en cours",
        HostWords::TrayAwaiting => "en attente de votre approbation",
        HostWords::TrayUnreadOne => "{{count}} notification non lue",
        HostWords::TrayUnreadOther => "{{count}} notifications non lues",
        HostWords::ChooseFolder => "Choisir un dossier",
        HostWords::TrayTooltip => "{{app}} : {{status}}",
        HostWords::FailureCause => "{{app}} n'a pas pu démarrer : {{cause}}.",
        HostWords::FailureArguments => {
            "les arguments de lancement n'ont pas été compris ({{detail}})"
        },
        HostWords::FailureData => "ses données n'ont pas pu être ouvertes ({{detail}})",
        HostWords::FailureDriver => "le pilote de test n'a pas pu démarrer ({{detail}})",
        HostWords::FailureWindow => "la fenêtre n'a pas pu s'ouvrir ({{detail}})",
        HostWords::FailureLogAt => "Le journal se trouve dans {{folder}}.",
        HostWords::FailureNoLog => {
            "Aucun fichier journal n'a pu être écrit ; la cause ci-dessus est tout ce qu'il y a."
        },
        HostWords::FailureOpenLog => "Ouvrir le dossier des journaux",
        HostWords::FailureQuit => "Quitter",
    }
}
