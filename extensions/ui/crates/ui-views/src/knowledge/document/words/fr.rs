//! The knowledge document page: the words in French.

use super::DocumentWords;

#[must_use]
pub(super) const fn text(key: DocumentWords) -> &'static str {
    match key {
        DocumentWords::Page => "Document",
        DocumentWords::Crumbs => "Emplacement du document",
        DocumentWords::Properties => "Propriétés",
        DocumentWords::ShowProperties => "Afficher les propriétés",
        DocumentWords::HideProperties => "Masquer les propriétés",
        DocumentWords::NoProperties => "Cet espace ne déclare aucune propriété.",
        DocumentWords::Property => "{{name}} : {{value}}",
        DocumentWords::Yes => "Oui",
        DocumentWords::No => "Non",
        DocumentWords::NotSet => "Non renseigné",
        DocumentWords::Revision => "Révision {{number}}, modifiée par {{who}} {{ago}}",
        DocumentWords::RevisionAnon => "Révision {{number}}, modifiée {{ago}}",
        DocumentWords::Files => "Fichiers",
        DocumentWords::File => "{{name}}, {{size}} Ko",
        DocumentWords::Image => "Image {{name}}, {{size}} Ko",
        DocumentWords::EmptyBody => "Ce document n'a pas encore de texte.",
        DocumentWords::Loading => "Chargement du document",
        DocumentWords::Offline => "Vous êtes hors ligne. Voici la copie de votre dernière visite.",
        DocumentWords::Refused => "Vous ne pouvez pas ouvrir ce document",
        DocumentWords::Failed => "Le document ne s'est pas chargé",
        DocumentWords::Retry => "Réessayer",
        DocumentWords::NoDocumentTitle => "Aucun document ouvert",
        DocumentWords::NoDocument => "Choisissez un document dans l'arborescence.",
        DocumentWords::Title => "Titre",
        DocumentWords::Editor => "Modifier le Markdown",
        DocumentWords::Body => "Texte du document",
        DocumentWords::Source => "Source Markdown",
        DocumentWords::Save => "Enregistrer",
        DocumentWords::Cancel => "Annuler",
        DocumentWords::Clean => "Aucune modification",
        DocumentWords::Dirty => "Modifications non enregistrées",
        DocumentWords::Saving => "Enregistrement",
        DocumentWords::Saved => "Enregistré",
        DocumentWords::SaveFailed => "L'enregistrement n'a pas abouti",
        DocumentWords::SaveOffline => {
            "L'enregistrement demande une connexion. Vos modifications restent ici jusqu'au retour en ligne."
        },
        DocumentWords::ConflictTitle => "Quelqu'un a enregistré une version plus récente",
        DocumentWords::Conflict => {
            "{{who}} a enregistré la révision {{number}} {{ago}}, pendant votre modification."
        },
        DocumentWords::ConflictNext => {
            "Gardez la vôtre pour enregistrer par-dessus, ou chargez la leur et perdez vos modifications."
        },
        DocumentWords::Someone => "Quelqu'un",
        DocumentWords::KeepMine => "Garder ma version",
        DocumentWords::TakeTheirs => "Charger leur version",
        DocumentWords::DiscardTitle => "Abandonner vos modifications ?",
        DocumentWords::DiscardText => "Vos modifications de ce document seront perdues.",
        DocumentWords::Discard => "Abandonner",
        DocumentWords::KeepEditing => "Continuer la modification",
        DocumentWords::CmdCrumb => "Aller à un dossier parent",
        DocumentWords::CmdProperties => "Afficher ou masquer les propriétés",
        DocumentWords::CmdFlag => "Basculer une propriété oui ou non",
        DocumentWords::CmdOpenChoice => "Choisir la valeur d'une propriété",
        DocumentWords::CmdCloseChoice => "Fermer les choix de la propriété",
        DocumentWords::CmdChoose => "Définir la valeur de la propriété",
        DocumentWords::CmdTag => "Ajouter ou retirer une étiquette",
        DocumentWords::CmdFile => "Ouvrir un fichier du document",
        DocumentWords::CmdSave => "Enregistrer le document",
        DocumentWords::CmdDiscard => "Annuler la modification",
        DocumentWords::CmdConfirmDiscard => "Abandonner les modifications",
        DocumentWords::CmdKeepEditing => "Revenir à la modification",
        DocumentWords::CmdKeepMine => "Garder ma version et enregistrer",
        DocumentWords::CmdTakeTheirs => "Charger la version plus récente",
        DocumentWords::CmdRetry => "Recharger le document",
    }
}
