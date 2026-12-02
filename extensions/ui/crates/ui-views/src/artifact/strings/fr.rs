//! The working pane's words in French.

use super::ArtifactWords;

#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: ArtifactWords) -> &'static str {
    match key {
        ArtifactWords::Pane => "Volet de travail",
        ArtifactWords::Submit => "Envoyer",
        ArtifactWords::Required => "Remplissez ce champ.",
        ArtifactWords::NotANumber => "Saisissez un nombre, par exemple 42 ou 3,5.",
        ArtifactWords::CopyTable => "Copier le tableau",
        ArtifactWords::EmptyTable => "Aucune ligne pour l'instant.",
        ArtifactWords::EmptyList => "Aucun élément pour l'instant.",
        ArtifactWords::EmptyChart => "Aucune valeur à représenter pour l'instant.",
        ArtifactWords::EmptyText => "Aucun texte pour l'instant.",
        ArtifactWords::Done => "fait",
        ArtifactWords::NotDone => "à faire",
        ArtifactWords::Yes => "Oui",
        ArtifactWords::No => "Non",
        ArtifactWords::KindText => "Document",
        ArtifactWords::KindTable => "Tableau",
        ArtifactWords::KindList => "Liste",
        ArtifactWords::KindChart => "Graphique",
        ArtifactWords::KindForm => "Formulaire",
        ArtifactWords::Version => "Version {{n}}",
        ArtifactWords::RowOne => "{{count}} ligne",
        ArtifactWords::RowOther => "{{count}} lignes",
        ArtifactWords::CmdSubmit => "Envoyer le formulaire",
        ArtifactWords::CmdCopyTable => "Copier le tableau",
    }
}
