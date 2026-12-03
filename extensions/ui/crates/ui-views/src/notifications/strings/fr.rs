//! The inbox's words in French.

use super::NoticeWords;

#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
pub(super) const fn text(key: NoticeWords) -> &'static str {
    match key {
        NoticeWords::Inbox => "Boîte de réception",
        NoticeWords::Summary => "Ce qui s'est passé en votre absence, le plus récent d'abord.",
        NoticeWords::List => "Notifications",
        NoticeWords::MarkAll => "Tout marquer comme lu",
        NoticeWords::More => "Afficher les plus anciennes",
        NoticeWords::Empty => "Rien de nouveau.",
        NoticeWords::Unavailable => "Boîte de réception indisponible",
        NoticeWords::Retry => "Réessayer",
        NoticeWords::Toasts => "Notifications pendant votre travail",
        NoticeWords::Open => "Ouvrir",
        NoticeWords::UnreadRow => "Non lue : {{title}}",
        NoticeWords::AllRead => "Tout est lu",
        NoticeWords::UnreadOne => "{{count}} non lue",
        NoticeWords::UnreadOther => "{{count}} non lues",
        NoticeWords::UnreadCappedOne => "{{count}}+ non lue",
        NoticeWords::UnreadCappedOther => "{{count}}+ non lues",
        NoticeWords::Today => "Aujourd'hui",
        NoticeWords::Yesterday => "Hier",
        NoticeWords::PreviousWeek => "7 derniers jours",
        NoticeWords::PreviousMonth => "30 derniers jours",
        NoticeWords::Older => "Plus anciennes",
        NoticeWords::Marking => "Enregistrement",
        NoticeWords::MarkRefused => "Non enregistré",
        NoticeWords::ActionFailed => "Cette modification n'a pas été enregistrée. {{cause}}",
        NoticeWords::PushAsk => {
            "Autorisez les notifications pour être averti des approbations et des exécutions terminées."
        },
        NoticeWords::PushAllow => "Autoriser",
        NoticeWords::PushDenied => "Les notifications sont désactivées pour cette application.",
        NoticeWords::PushSettings => "Ouvrir les réglages",
        NoticeWords::PushUnavailable => "Cette version ne peut pas recevoir de notifications.",
        NoticeWords::PushReady => "Ce téléphone n'est pas enregistré pour les notifications.",
        NoticeWords::PushRegister => "Enregistrer",
        NoticeWords::PushRegistering => "Enregistrement de ce téléphone pour les notifications",
        NoticeWords::PushRevoke => "Arrêter",
        NoticeWords::PushRevoked => "Les notifications sont arrêtées sur ce téléphone.",
        NoticeWords::PushFailed => {
            "Ce téléphone n'a pas pu être enregistré pour les notifications. {{cause}}"
        },
        NoticeWords::PushRefused => {
            "Le jeton de notification fourni par ce téléphone a été refusé."
        },
        NoticeWords::PushRegistered => {
            "Enregistré pour les notifications via {{provider}} {{when}}."
        },
        NoticeWords::Opening => "Ouverture de la notification",
        NoticeWords::OpenUnknown => "Cette notification n'est plus sur l'instance.",
        NoticeWords::OpenFailed => "La notification n'a pas pu être ouverte.",
        NoticeWords::OpenUnavailable => {
            "Cette notification mène à {{destination}}, que cet appareil ne propose pas."
        },
        NoticeWords::BackToInbox => "Retour à la boîte de réception",
        NoticeWords::NotStated => "L'instance n'a pas encore indiqué si elle propose ceci ici.",
        NoticeWords::Closed => "{{destination}} indisponible",
        NoticeWords::CmdOpen => "Ouvrir la notification sélectionnée",
        NoticeWords::CmdRead => "Marquer la notification sélectionnée comme lue",
        NoticeWords::CmdAll => "Marquer toutes les notifications comme lues",
        NoticeWords::CmdRefresh => "Actualiser la boîte de réception",
        NoticeWords::CmdMore => "Afficher les notifications plus anciennes",
        NoticeWords::CmdAsk => "Demander l'accès à la boîte de réception",
        NoticeWords::CmdAllowPush => "Autoriser les notifications sur cet appareil",
        NoticeWords::CmdOsPush => "Ouvrir les réglages de notification du système",
        NoticeWords::CmdRegisterPush => "Activer les notifications push",
        NoticeWords::CmdRevokePush => "Désactiver les notifications push",
        NoticeWords::CmdRetryMark => "Marquer à nouveau la notification comme lue",
        NoticeWords::CmdRetryOpening => "Rouvrir la notification",
        NoticeWords::CmdOpenReference => "Ouvrir la conversation mentionnée",
        NoticeWords::PushAskTitle => "Recevez les notifications sur ce téléphone",
        NoticeWords::PushDeniedTitle => "Les notifications sont désactivées",
        NoticeWords::PushFailedTitle => "Les notifications n'ont pas pu être activées",
        NoticeWords::EmptyTitle => "Vous êtes à jour.",
        NoticeWords::EmptyNext => {
            "Les mentions, résultats et demandes qui vous concernent apparaissent ici."
        },
        NoticeWords::Loading => "Chargement des notifications",
        NoticeWords::StaleSince => "Affiché depuis {{when}}. {{cause}}",
        NoticeWords::Refresh => "Actualiser",
        NoticeWords::NotHere => "Indisponible ici",
        NoticeWords::UnreadMark => "Non lue",
        NoticeWords::RowSaid => "{{title}}, {{body}}, {{when}}",
        NoticeWords::Detail => "Notification",
        NoticeWords::Received => "{{day}}, {{when}}",
    }
}
