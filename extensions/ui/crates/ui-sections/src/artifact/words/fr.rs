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
        ArtifactSay::More => "Plus",
    }
}
