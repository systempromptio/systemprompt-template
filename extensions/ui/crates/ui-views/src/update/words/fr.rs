//! The update views' words in French.

use super::UpdateFlowWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: UpdateFlowWords) -> &'static str {
    match key {
        UpdateFlowWords::PillNew => "Nouvelle version {{version}}",
        UpdateFlowWords::PillDownloading => "Téléchargement de {{version}} : {{percent}} %",
        UpdateFlowWords::PillDownloadingSoon => "Téléchargement de {{version}}",
        UpdateFlowWords::PillReady => "Installer et redémarrer",
        UpdateFlowWords::PillRequired => "Redémarrage pour la mise à jour dans {{time}}",
        UpdateFlowWords::PillFailed => "La mise à jour a échoué : réessayer",
        UpdateFlowWords::PillInstalling => "Installation…",
        UpdateFlowWords::FlowTitle => "La version {{version}} est prête",
        UpdateFlowWords::FlowRequiredTitle => "La version {{version}} est obligatoire",
        UpdateFlowWords::FlowFrom => "Vous avez la version {{current}}.",
        UpdateFlowWords::WhatsNew => "Nouveautés",
        UpdateFlowWords::NotesLoading => "Chargement des nouveautés",
        UpdateFlowWords::NotesEmpty => "Cette version n’indique aucun changement.",
        UpdateFlowWords::NotesOffline => {
            "Vous êtes hors ligne : les nouveautés s’affichent une fois la connexion revenue."
        },
        UpdateFlowWords::NotesRefused => {
            "Votre organisation n’affiche pas les notes de version ici."
        },
        UpdateFlowWords::NotesFailed => "Les nouveautés n’ont pas pu se charger : {{reason}}",
        UpdateFlowWords::Downloading => "Téléchargement : {{percent}} %",
        UpdateFlowWords::DownloadingSoon => "Téléchargement",
        UpdateFlowWords::Installing => {
            "Installation de la mise à jour. L’application redémarre d’elle-même."
        },
        UpdateFlowWords::Countdown => {
            "Cette version est obligatoire : l’application redémarre pour l’installer dans {{time}}. Enregistrez votre travail."
        },
        UpdateFlowWords::Failed => "La mise à jour ne s’est pas installée : {{reason}}",
        UpdateFlowWords::WillTonight => {
            "La mise à jour s’installe cette nuit, pendant votre absence."
        },
        UpdateFlowWords::WillOnQuit => {
            "La mise à jour s’installe la prochaine fois que vous quittez."
        },
        UpdateFlowWords::Later => "Plus tard",
        UpdateFlowWords::Tonight => "Cette nuit",
        UpdateFlowWords::OnQuit => "En quittant",
        UpdateFlowWords::RestartNow => "Redémarrer maintenant",
        UpdateFlowWords::Retry => "Réessayer",
        UpdateFlowWords::Close => "Fermer",
        UpdateFlowWords::KeepRunning => "Continuer après la fermeture",
        UpdateFlowWords::KeepRunningOn => {
            "Les tâches de cet appareil continuent quand la fenêtre est fermée."
        },
        UpdateFlowWords::KeepRunningOff => {
            "Les tâches de cet appareil ne s’exécutent que lorsque l’application est ouverte."
        },
        UpdateFlowWords::CloseTitle => "{{app}} continue de tourner",
        UpdateFlowWords::CloseText => {
            "Fermer la fenêtre laisse {{app}} tourner : les tâches de cet appareil continuent. La synchronisation, Drive et le contrôle à distance s’arrêtent quand vous quittez. Modifiez ce choix dans Réglages, Mises à jour."
        },
        UpdateFlowWords::CloseKeep => "Continuer",
        UpdateFlowWords::CloseQuit => "Quitter plutôt",
        UpdateFlowWords::AboutVersion => "Version",
        UpdateFlowWords::AboutChannel => "Canal",
        UpdateFlowWords::AboutCohort => "Groupe de déploiement",
        UpdateFlowWords::AboutFacts => "À propos de cette version",
        UpdateFlowWords::AboutCheck => "Rechercher des mises à jour",
        UpdateFlowWords::AboutChecking => "Vérification…",
        UpdateFlowWords::AboutInstall => "Redémarrer pour mettre à jour",
        UpdateFlowWords::AboutDownload => "Télécharger la mise à jour",
        UpdateFlowWords::AboutCurrent => "{{app}} est à jour.",
        UpdateFlowWords::AboutFailed => {
            "{{app}} n’a pas pu rechercher de mises à jour. Réessayez dans un instant."
        },
        UpdateFlowWords::AboutDownloadingVersion => "Téléchargement de la version {{version}}…",
        UpdateFlowWords::AboutAvailable => "La version {{version}} est disponible.",
        UpdateFlowWords::AboutSupport => "Assistance",
        UpdateFlowWords::CmdOpen => "Afficher la mise à jour",
        UpdateFlowWords::CmdLater => "Installer la mise à jour plus tard",
        UpdateFlowWords::CmdTonight => "Installer la mise à jour cette nuit",
        UpdateFlowWords::CmdOnQuit => "Installer la mise à jour en quittant",
        UpdateFlowWords::CmdRestart => "Redémarrer pour installer la mise à jour",
        UpdateFlowWords::CmdRetry => "Réessayer la mise à jour",
        UpdateFlowWords::CmdDownload => "Télécharger la mise à jour depuis sa page",
        UpdateFlowWords::CmdToggleKeep => "Continuer après la fermeture, oui ou non",
        UpdateFlowWords::CmdKeep => "Continuer avec la fenêtre fermée",
        UpdateFlowWords::CmdQuit => "Quitter à la fermeture de la fenêtre",
        UpdateFlowWords::CmdSupport => "Ouvrir l’assistance",
    }
}
