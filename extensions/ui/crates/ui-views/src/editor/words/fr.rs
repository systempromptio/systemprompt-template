//! The document editor's words in French.

use super::ChromeWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: ChromeWords) -> &'static str {
    match key {
        ChromeWords::Editor => "Éditeur de document",
        ChromeWords::Toolbar => "Mise en forme",
        ChromeWords::Style => "Style de paragraphe",
        ChromeWords::Paragraph => "Texte",
        ChromeWords::Heading1 => "Titre 1",
        ChromeWords::Heading2 => "Titre 2",
        ChromeWords::Heading3 => "Titre 3",
        ChromeWords::Bulleted => "Liste à puces",
        ChromeWords::Numbered => "Liste numérotée",
        ChromeWords::Quote => "Citation",
        ChromeWords::CodeBlock => "Bloc de code",
        ChromeWords::Divider => "Séparateur",
        ChromeWords::PageBreak => "Saut de page",
        ChromeWords::Table => "Tableau",
        ChromeWords::Undo => "Annuler",
        ChromeWords::Redo => "Rétablir",
        ChromeWords::Bold => "Gras",
        ChromeWords::Italic => "Italique",
        ChromeWords::Underline => "Souligné",
        ChromeWords::Strike => "Barré",
        ChromeWords::InlineCode => "Code en ligne",
        ChromeWords::ClearFormat => "Effacer la mise en forme",
        ChromeWords::Link => "Lien",
        ChromeWords::RemoveLink => "Supprimer le lien",
        ChromeWords::LinkTitle => "Adresse du lien (https, mailto ou chemin d’une page)",
        ChromeWords::Indent => "Augmenter le retrait",
        ChromeWords::Outdent => "Diminuer le retrait",
        ChromeWords::More => "Plus d’outils",
        ChromeWords::Comment => "Commenter",
        ChromeWords::Bubble => "Outils de la sélection",
        ChromeWords::Slash => "Insérer un bloc",
        ChromeWords::SlashEmpty => "Aucun bloc ne correspond à « {{query}} »",
        ChromeWords::Mention => "Mentionner quelqu’un",
        ChromeWords::MentionEmpty => "Personne ne correspond à « {{query}} »",
        ChromeWords::TableTools => "Outils de tableau",
        ChromeWords::AddRow => "Ajouter une ligne",
        ChromeWords::RemoveRow => "Supprimer la ligne",
        ChromeWords::AddColumn => "Ajouter une colonne",
        ChromeWords::RemoveColumn => "Supprimer la colonne",
        ChromeWords::HeaderRow => "Ligne d’en-tête",
        ChromeWords::ShowSource => "Markdown",
        ChromeWords::ShowRich => "Texte enrichi",
        ChromeWords::SourceNote => {
            "Le Markdown de ce document, en lecture seule. Modifiez en texte enrichi."
        },
        ChromeWords::Words => "{{count}} mots",
        ChromeWords::Status => "État de l’enregistrement",
        ChromeWords::Saving => "Enregistrement…",
        ChromeWords::Saved => "Enregistré",
        ChromeWords::Unsaved => "Modifications non enregistrées",
        ChromeWords::Offline => "Hors ligne : {{count}} modifications attendent d’être envoyées",
        ChromeWords::AccessChanged => {
            "Votre accès a changé ; les modifications non envoyées n’ont pas été gardées"
        },
        ChromeWords::Retry => "Réessayer maintenant",
        ChromeWords::ReadOnly => "Lecture seule",
        ChromeWords::ReasonView => {
            "Vous pouvez voir ce document, pas le modifier. Demandez l’accès en modification à son propriétaire."
        },
        ChromeWords::ReasonComment => "Vous pouvez commenter ce document, pas le modifier.",
        ChromeWords::ReasonRevoked => {
            "Votre accès en modification a été retiré pendant que le document était ouvert."
        },
        ChromeWords::ReasonFormat => "Cette partie du document ne peut pas être modifiée ici.",
        ChromeWords::CmdMenuUp => "Monter dans le menu ouvert",
        ChromeWords::CmdMenuDown => "Descendre dans le menu ouvert",
        ChromeWords::CmdMenuPick => "Choisir l’entrée en surbrillance",
        ChromeWords::CmdMenuClose => "Fermer le menu ouvert",
        ChromeWords::CmdStyles => "Afficher les styles de paragraphe",
        ChromeWords::CmdMore => "Afficher plus d’outils",
        ChromeWords::CmdPerson => "Mentionner cette personne",
        ChromeWords::CmdSaveLink => "Appliquer le lien",
        ChromeWords::CmdSource => "Basculer entre texte enrichi et Markdown",
        ChromeWords::CmdRetry => "Envoyer maintenant les modifications en attente",
    }
}
