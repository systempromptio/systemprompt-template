//! What the Artifacts section says in French.

use super::ArtifactSay;

#[must_use]
pub(super) const fn text(key: ArtifactSay) -> &'static str {
    match key {
        ArtifactSay::Expand => "Développer",
        ArtifactSay::Collapse => "Réduire",
        ArtifactSay::OpenInPane => "Ouvrir dans le panneau",
        ArtifactSay::Copy => "Copier le tableau",
        ArtifactSay::Copied => "Copié",
        ArtifactSay::Filter => "Filtrer les lignes",
        ArtifactSay::ClearFilter => "Effacer le filtre",
        ArtifactSay::NoMatch => "Aucune ligne ne correspond au filtre.",
        ArtifactSay::SortedAsc => "Tri croissant",
        ArtifactSay::SortedDesc => "Tri décroissant",
        ArtifactSay::Submit => "Envoyer",
        ArtifactSay::Sending => "Envoi en cours",
        ArtifactSay::Sent => "Envoyé",
        ArtifactSay::NotSent => "Non envoyé. Réessayez.",
        ArtifactSay::Stale => {
            "Ce formulaire a une version plus récente. Vérifiez-le, puis envoyez-le à nouveau."
        },
        ArtifactSay::Withheld => "Pas encore disponible sur cet appareil.",
        ArtifactSay::Unreadable => "L’artefact n’a pas pu être lu.",
        ArtifactSay::Retry => "Réessayer",
        ArtifactSay::Required => "Obligatoire",
        ArtifactSay::KindText => "Texte",
        ArtifactSay::KindTable => "Tableau",
        ArtifactSay::KindList => "Liste",
        ArtifactSay::KindChart => "Graphique",
        ArtifactSay::KindForm => "Formulaire",
        ArtifactSay::Version => "Version {{n}}",
        ArtifactSay::Count => "{{n}} artefacts",
        ArtifactSay::CountOne => "1 artefact",
        ArtifactSay::ListTitle => "Artefacts de cette conversation",
        ArtifactSay::Empty => "Aucun artefact dans cette conversation pour l’instant.",
        ArtifactSay::Loading => "Chargement",
        ArtifactSay::Edit => "Modifier",
        ArtifactSay::Save => "Enregistrer",
        ArtifactSay::Cancel => "Annuler",
        ArtifactSay::Saving => "Enregistrement",
        ArtifactSay::Saved => "Enregistré",
        ArtifactSay::AddItem => "Ajouter un élément",
        ArtifactSay::AddRow => "Ajouter une ligne",
        ArtifactSay::RemoveItem => "Retirer l’élément",
        ArtifactSay::RemoveRow => "Retirer la ligne",
        ArtifactSay::EditRow => "Modifier la ligne",
        ArtifactSay::Tick => "Cocher",
        ArtifactSay::Untick => "Décocher",
        ArtifactSay::Versions => "Version {{n}} · {{held}} conservées",
        ArtifactSay::VersionsTitle => "Versions",
        ArtifactSay::Preview => "Aperçu",
        other => more(other),
    }
}

const fn more(key: ArtifactSay) -> &'static str {
    match key {
        ArtifactSay::Restore => "Restaurer",
        ArtifactSay::BackToLatest => "Revenir à la dernière",
        ArtifactSay::ShowingVersion => "Version {{n}} affichée",
        ArtifactSay::NotHeld => "Non conservée sur cet appareil",
        ArtifactSay::Current => "Actuelle",
        ArtifactSay::KeptContext => "Artefacts conservés",
        ArtifactSay::KindMetrics => "Indicateurs",
        ArtifactSay::KindDashboard => "Tableau de bord",
        ArtifactSay::KindImage => "Image",
        ArtifactSay::StaleEdit => {
            "Modifié ailleurs ; votre modification a été annulée. Version {{n}} désormais."
        },
        ArtifactSay::Unwritable => {
            "Votre modification n’a pas pu être enregistrée ; elle a été annulée."
        },
        ArtifactSay::Invalid => "Cette modification ne convient pas à cet artefact.",
        ArtifactSay::Untold => "Enregistré, mais l’agent n’a pas été prévenu.",
        ArtifactSay::Dismiss => "Fermer",
        ArtifactSay::NestedBlock => "Un tableau de bord dans un tableau de bord n’est pas affiché.",
        ArtifactSay::TellHead => "J’ai modifié « {{title}} » (version {{n}})",
        ArtifactSay::TellTicked => "coché « {{title}} »",
        ArtifactSay::TellUnticked => "décoché « {{title}} »",
        ArtifactSay::TellRenamed => "renommé « {{from}} » en « {{to}} »",
        ArtifactSay::TellAdded => "ajouté « {{title}} »",
        ArtifactSay::TellRemoved => "retiré « {{title}} »",
        ArtifactSay::TellCell => "mis {{column}} de {{row}} à « {{value}} »",
        ArtifactSay::TellRowAdded => "ajouté une ligne",
        ArtifactSay::TellRowRemoved => "retiré la ligne {{row}}",
        ArtifactSay::TellText => "réécrit le texte",
        ArtifactSay::TellRestored => "restauré la version {{n}}",
        ArtifactSay::TellMore => "et {{n}} de plus",
        ArtifactSay::Keep => "Conserver",
        ArtifactSay::Keeping => "Conservation",
        ArtifactSay::KeptWord => "Conservé",
        ArtifactSay::KeepFailed => "Non conservé. Réessayez.",
        ArtifactSay::UpdateKept => "Mettre à jour la copie",
        ArtifactSay::Pin => "Épingler",
        ArtifactSay::Unpin => "Désépingler",
        ArtifactSay::OpenInDrive => "Ouvrir dans Drive",
        ArtifactSay::Refresh => "Actualiser",
        ArtifactSay::DeclareLine => {
            "Laisser cet artefact utiliser {{tools}} sur {{server}} en votre nom ?"
        },
        ArtifactSay::DeclareAllow | ArtifactSay::ConnectorAllow => "Autoriser",
        ArtifactSay::DeclareNotNow => "Pas maintenant",
        ArtifactSay::Declaring => "Autorisation",
        ArtifactSay::ConnectorLine => "Autoriser {{server}} pour cet artefact ?",
        ArtifactSay::ConnectorDeny => "Refuser",
        ArtifactSay::ConnectorDenied => "Le connecteur n’est pas autorisé pour cet artefact.",
        ArtifactSay::BoundNoEdit => {
            "Données en direct : une actualisation remplacerait votre modification."
        },
        ArtifactSay::MissingFields => "{{n}} champs introuvables",
        other => rest(other),
    }
}

const fn rest(key: ArtifactSay) -> &'static str {
    match key {
        ArtifactSay::LiveReauth => "Votre connexion a expiré.",
        ArtifactSay::LiveReauthNext => "Reconnectez-vous, puis appuyez sur Actualiser.",
        ArtifactSay::LiveNeedsReauth => "Le connecteur vous demande de vous reconnecter.",
        ArtifactSay::LiveNeedsReauthNext => {
            "Reconnectez-vous au connecteur, puis appuyez sur Actualiser."
        },
        ArtifactSay::LiveNotConnected => "Le connecteur n’est pas connecté.",
        ArtifactSay::LiveNotConnectedNext => {
            "Connectez {{server}} dans Réglages, puis appuyez sur Actualiser."
        },
        ArtifactSay::LiveBlocked => "Bloqué par la politique.",
        ArtifactSay::LiveBlockedNext => {
            "La politique de cette instance interdit cet outil aux artefacts. Demandez à un administrateur."
        },
        ArtifactSay::LiveApproval => "Cet accord a déjà servi ou a expiré.",
        ArtifactSay::LiveApprovalNext => {
            "Demandez-le à nouveau : appuyez sur Actualiser ou relancez l’action."
        },
        ArtifactSay::LiveToolError => "L’outil a répondu par une erreur.",
        ArtifactSay::LiveToolErrorNext => {
            "L’outil a répondu par une erreur. Demandez à l’agent de vérifier la liaison."
        },
        ArtifactSay::LiveUnavailable => "Le connecteur est indisponible.",
        ArtifactSay::LiveUnavailableNext => {
            "Le connecteur n’est pas disponible pour l’instant. Réessayez plus tard."
        },
        ArtifactSay::LiveNotDeclared => "Cet artefact n’est pas autorisé à utiliser l’outil.",
        ArtifactSay::LiveNotDeclaredNext => {
            "Autorisez-le sur la ligne ci-dessus, puis appuyez sur Actualiser."
        },
        ArtifactSay::LiveNotWriter => {
            "Seule une personne pouvant modifier ce document peut l’autoriser."
        },
        ArtifactSay::LiveNotWriterNext => {
            "Demandez au propriétaire du document de l’ouvrir et de l’autoriser."
        },
        ArtifactSay::LiveConflict => "Le document a changé ailleurs.",
        ArtifactSay::LiveConflictNext => "Rouvrez la conversation, puis réessayez.",
        ArtifactSay::LiveTooLarge => "La réponse était trop volumineuse.",
        ArtifactSay::LiveTooLargeNext => "Demandez à l’agent de restreindre la liaison.",
        ArtifactSay::LiveInvalid => "La demande n’a pas été acceptée.",
        ArtifactSay::LiveInvalidNext => "Demandez à l’agent de vérifier la liaison.",
        ArtifactSay::LiveOffline => "Aucune connexion à l’instance.",
        ArtifactSay::LiveOfflineNext => "Vérifiez votre connexion, puis appuyez sur Actualiser.",
        ArtifactSay::LiveFailed => "Cela n’a pas fonctionné.",
        ArtifactSay::LiveFailedNext => "Réessayez plus tard.",
        ArtifactSay::LiveWithheld => {
            "Les données en direct ne sont pas encore disponibles sur cet appareil."
        },
        ArtifactSay::LiveWithheldNext => "Ouvrez cet artefact sur l’ordinateur.",
        ArtifactSay::LiveNotInManifest => {
            "Cet outil ne fait pas partie de ce que l’artefact peut utiliser."
        },
        ArtifactSay::LiveNotInManifestNext => {
            "Demandez à l’agent de le proposer, puis autorisez-le ici."
        },
        ArtifactSay::LiveNoContext => {
            "Cette conversation n’a pas pu être enregistrée sur l’instance."
        },
        ArtifactSay::LiveNoContextNext => "Reconnectez-vous, puis réessayez.",
        ArtifactSay::ActionRunning => "En cours",
        ArtifactSay::ActionChanged => {
            "Cette action a changé depuis la demande. Rien n’a été envoyé ; choisissez Ne pas autoriser et redemandez."
        },
        ArtifactSay::KeptCount => "{{n}} conservés",
        ArtifactSay::More => "Plus",
        _ => "",
    }
}
