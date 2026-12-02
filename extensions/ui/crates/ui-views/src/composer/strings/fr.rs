//! The composer's words in French.

use super::ComposerWords;

#[must_use]
pub(super) const fn text(key: ComposerWords) -> &'static str {
    match key {
        ComposerWords::Composer => "Zone de rédaction",
        ComposerWords::Message => "Message",
        ComposerWords::Placeholder => "Demandez une modification, une relecture ou une réponse",
        ComposerWords::PlaceholderStreaming => "Complétez la demande pendant son exécution",
        ComposerWords::Send => "Envoyer",
        ComposerWords::Sending => "Envoi en cours",
        ComposerWords::Stop => "Arrêter",
        ComposerWords::Stopping => "Arrêt en cours",
        ComposerWords::Stopped => {
            "Vous avez arrêté cette réponse. Envoyez un message pour continuer."
        },
        ComposerWords::NotDone => "Sans effet : {{cause}}",
        ComposerWords::Attach => "Joindre des fichiers",
        ComposerWords::Attachments => "Pièces jointes",
        ComposerWords::NoModel => "Choisir un modèle",
        ComposerWords::Model => "Modèle : {{name}}, changer de modèle",
        ComposerWords::Greeting => "Sur quoi travaillons-nous ?",
        ComposerWords::Suggestions => "Suggestions",
        ComposerWords::Dictate => "Dicter",
        ComposerWords::StopDictation => "Arrêter la dictée",
        ComposerWords::Listening => "À l’écoute",
        ComposerWords::Heard => "Entendu : {{words}}",
        ComposerWords::UploadOpening => "Lecture",
        ComposerWords::Uploading => "{{sent}} sur {{total}} Ko",
        ComposerWords::Uploaded => "Prêt",
        ComposerWords::Remove => "Retirer {{name}}",
        ComposerWords::KindImage => "Image",
        ComposerWords::KindPdf => "PDF",
        ComposerWords::KindFile => "Fichier",
        ComposerWords::Bytes => "{{count}} octets",
        ComposerWords::NoGit => "Pas de Git",
        ComposerWords::NoGitLabel => "Pas un dépôt git",
        ComposerWords::Context => "Contexte de la session",
        ComposerWords::Project => "Projet : {{name}}, changer de projet",
        ComposerWords::Branch => "Branche : {{name}}",
        ComposerWords::Agent => "Agent : {{name}}",
        ComposerWords::TokensShort => "{{amount}} k jetons",
        ComposerWords::TokensFew => "{{count}} jetons",
        ComposerWords::TokensLabel => "Jetons utilisés dans cette session : {{tokens}}",
        ComposerWords::PaletteModel => "Changer de modèle",
        ComposerWords::PaletteSuggestion => "Utiliser la suggestion sélectionnée",
        ComposerWords::PaletteDictate => "Démarrer ou arrêter la dictée",
        ComposerWords::PaletteCommands => "Exécuter une commande",
        ComposerWords::PaletteMentions => "Mentionner un fichier",
        ComposerWords::PaletteCommand => "Exécuter la commande sélectionnée",
        ComposerWords::PaletteMention => "Mentionner le fichier sélectionné",
        ComposerWords::PalettePaste => "Joindre l’image copiée",
    }
}
