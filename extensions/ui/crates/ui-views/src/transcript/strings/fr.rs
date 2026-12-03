//! The transcript's words in French.

use super::TranscriptWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: TranscriptWords) -> &'static str {
    match key {
        TranscriptWords::Transcript => "Conversation",
        TranscriptWords::Loading => "Chargement de la conversation",
        TranscriptWords::You => "Vous",
        TranscriptWords::Assistant => "Assistant",
        TranscriptWords::Copy => "Copier",
        TranscriptWords::Copied => "Copié",
        TranscriptWords::RevertToHere => "Revenir à ce point",
        TranscriptWords::ShowMore => "Afficher plus",
        TranscriptWords::ShowLess => "Afficher moins",
        TranscriptWords::MessageActions => "Actions du message",
        TranscriptWords::Reasoning => "Raisonnement",
        TranscriptWords::ReasoningLive => "Raisonnement en cours",
        TranscriptWords::ReasoningFor => "Raisonnement en cours · {{seconds}} s",
        TranscriptWords::Working | TranscriptWords::Running => "En cours",
        TranscriptWords::ShowDetails => "Afficher les détails : {{what}}",
        TranscriptWords::HideDetails => "Masquer les détails : {{what}}",
        TranscriptWords::Input => "Entrée",
        TranscriptWords::Output => "Sortie",
        TranscriptWords::Changes => "Modifications",
        TranscriptWords::NewBelow => "Nouveaux messages plus bas",
        TranscriptWords::NewBelowMany => "{{count}} nouveaux messages plus bas",
        TranscriptWords::JumpToEnd | TranscriptWords::PaletteJump => "Aller au dernier message",
        TranscriptWords::LoadEarlier => "Charger les messages précédents ({{count}} de plus)",
        TranscriptWords::Retry | TranscriptWords::RetryLoad => "Réessayer",
        TranscriptWords::Approval => "Demande d’approbation",
        TranscriptWords::AskedBy => "de {{agent}}",
        TranscriptWords::Compacted => {
            "Les échanges précédents ont été résumés pour gagner de la place"
        },
        TranscriptWords::Unavailable => "Conversation indisponible",
        TranscriptWords::OfflineTitle => "Hors ligne",
        TranscriptWords::Offline => "Les nouveaux messages arriveront au retour de la connexion.",
        TranscriptWords::FactRule => "Retenue par",
        TranscriptWords::FactGrant => "Approuver autorise",
        TranscriptWords::GrantOnce => "Cet appel, une fois",
        TranscriptWords::FactLapses => "Expire",
        TranscriptWords::LapsesNow => "Maintenant",
        TranscriptWords::LapsesMinutes => "Dans {{minutes}} min",
        TranscriptWords::LapsesHours => "Dans {{hours}} h {{minutes}} min",
        TranscriptWords::TimedOut => "Délai dépassé sans réponse ; l’appel n’a pas été exécuté",
        TranscriptWords::WaitingDecision => "En attente de votre décision",
        TranscriptWords::GoToRequest => "Aller à la demande à la place de la zone de rédaction",
        TranscriptWords::NotFound => "L’instance ne détient plus cette demande",
        TranscriptWords::RuleHeld => "Règle : {{rule}}",
        TranscriptWords::Waiting => "En attente",
        TranscriptWords::Done => "Terminé",
        TranscriptWords::FailedTool => "Échec de l’outil",
        TranscriptWords::RuleTitle => "Bloqué par une règle",
        TranscriptWords::DeniedByYou => "Vous l’avez refusé",
        TranscriptWords::Stopped => "Arrêté",
        TranscriptWords::NextRule => {
            "Modifiez la règle dans Réglages, Autorisations, ou essayez autrement."
        },
        TranscriptWords::NextRejected => {
            "Indiquez quoi faire à la place dans votre prochain message."
        },
        TranscriptWords::NextTool => "L’assistant le voit et peut réessayer.",
        TranscriptWords::NextLoad => "Vérifiez la connexion, puis réessayez.",
        TranscriptWords::NextApproval => "Approuvez-la ou refusez-la à nouveau.",
        TranscriptWords::NextStream => "Ce qui est arrivé est conservé. Réessayez pour le suivre.",
        TranscriptWords::NextRefused => {
            "Demandez l’accès à un administrateur, ou ouvrez une autre conversation."
        },
        TranscriptWords::Paused => {
            "En pause tant que l’app est en arrière-plan. Elle rattrape son retard à votre retour."
        },
        TranscriptWords::RefusedOpen => "L’instance a refusé d’ouvrir cette conversation",
        TranscriptWords::Reconnecting => "Connexion perdue. Reconnexion",
        TranscriptWords::ReconnectingAttempt => {
            "Connexion perdue. Reconnexion, tentative {{attempt}}"
        },
        TranscriptWords::SentAt => "Envoyé {{ago}}, {{at}}",
        TranscriptWords::AtUtc => "{{date}}, {{time}} UTC",
        TranscriptWords::ApprovedOnce => "Approuvé une fois",
        TranscriptWords::ApprovedSession => "Approuvé pour cette session",
        TranscriptWords::AlwaysAllowed => "Toujours autorisé",
        TranscriptWords::Denied => "Refusé",
        TranscriptWords::DeniedBecause => "Refusé : {{reason}}",
        TranscriptWords::DecidedByYou => "{{decision}} par vous",
        TranscriptWords::DecidedElsewhere => "{{decision}} sur un autre appareil",
        TranscriptWords::DecidedByOther => "{{decision}} par {{who}} sur un autre appareil",
        TranscriptWords::Today => "Aujourd’hui",
        TranscriptWords::Yesterday => "Hier",
        TranscriptWords::DaysAgo => "Il y a {{count}} jours",
        TranscriptWords::LastWeek => "La semaine dernière",
        TranscriptWords::WeeksAgo => "Il y a {{count}} semaines",
        TranscriptWords::JustNow => "à l’instant",
        TranscriptWords::MinAgo => "il y a {{count}} min",
        TranscriptWords::HoursAgo => "il y a {{count}} h",
        TranscriptWords::DaysShort => "il y a {{count}} j",
        TranscriptWords::ExitCode => "Code {{code}}",
        TranscriptWords::WillRead => "L’assistant va lire ce fichier.",
        TranscriptWords::WillReadMany => "L’assistant va lire ces fichiers.",
        TranscriptWords::WillChange => "L’assistant va modifier ce fichier.",
        TranscriptWords::WillChangeMany => "L’assistant va modifier ces fichiers.",
        TranscriptWords::WillRun => "L’assistant va exécuter cette commande.",
        TranscriptWords::WillFetch => "L’assistant va récupérer cette adresse.",
        TranscriptWords::WillOutside => {
            "L’assistant va travailler hors du projet, dans ce dossier."
        },
        TranscriptWords::WillUse => {
            "L’assistant va utiliser {{permission}} sur ce qui est affiché ci-dessous."
        },
        TranscriptWords::TokenOne => "{{count}} jeton",
        TranscriptWords::TokenOther => "{{count}} jetons",
        TranscriptWords::UsageFirst => "premier jeton en {{time}}",
        TranscriptWords::UsageIn => "{{count}} en entrée",
        TranscriptWords::UsageInCached => "{{count}} en entrée ({{cached}} en cache)",
        TranscriptWords::UsageOut => "{{count}} en sortie",
        TranscriptWords::PaletteFocusHeld => "Aller à la demande en attente",
        TranscriptWords::PaletteEarlier => "Charger les messages précédents",
        TranscriptWords::PaletteReload => "Recharger la conversation",
        TranscriptWords::PaletteCopy => "Copier le message sélectionné",
        TranscriptWords::PaletteRevert => "Revenir au message sélectionné",
        TranscriptWords::PaletteOpenReference => "Ouvrir la conversation mentionnée",
    }
}
