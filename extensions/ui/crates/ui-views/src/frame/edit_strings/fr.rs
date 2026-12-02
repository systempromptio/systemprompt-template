//! A session's edits' words in French.

use super::EditWords;

#[must_use]
pub(super) const fn text(key: EditWords) -> &'static str {
    match key {
        EditWords::Changes => "Modifications",
        EditWords::ChangedFiles => "Fichiers modifiés",
        EditWords::NoChanges => "Aucune modification de fichier",
        EditWords::Back => "Retour",
        EditWords::Diff => "Différences",
        EditWords::Binary => "Un fichier binaire ; ses modifications ne sont pas affichées",
        EditWords::NoLines => "Aucune ligne modifiée",
        EditWords::RevertTitle => "Revenir avant ce message",
        EditWords::RevertBody => {
            "Ce message et tous les suivants sont masqués, et les modifications de fichiers qu'ils ont faites sont annulées. Restaurer les rétablit tant que le message suivant n'est pas envoyé."
        },
        EditWords::Revert => "Rétablir",
        EditWords::Reverted => {
            "Retour à un message précédent. Envoyer un message le rend définitif."
        },
        EditWords::Restore => "Restaurer",
        EditWords::MenuRename => "Renommer",
        EditWords::RenameTitle => "Renommer la session",
        EditWords::RenameField => "Nom",
        EditWords::Save => "Enregistrer",
        EditWords::CmdSignOut => "Se déconnecter",
        EditWords::CmdCloseOtherTabs => "Fermer les autres onglets",
        EditWords::CmdSessionAction => "Utiliser l'option sélectionnée du menu de session",
        EditWords::CmdConfirmDelete => "Supprimer la session",
        EditWords::CmdCancelDelete => "Conserver la session",
        EditWords::CmdOpenChange => "Ouvrir le fichier modifié sélectionné",
        EditWords::CmdCloseChange => "Retour aux fichiers modifiés",
        EditWords::CmdExpandFold => "Afficher les lignes inchangées sélectionnées",
        EditWords::CmdConfirmRevert => "Revenir au message",
        EditWords::CmdCancelRevert => "Conserver la conversation",
        EditWords::CmdUnrevert => "Restaurer les messages annulés",
        EditWords::CmdConfirmRename => "Enregistrer le nouveau nom",
        EditWords::CmdCancelRename => "Conserver l'ancien nom",
        EditWords::ChangedFile => "{{path}}, {{added}} ajoutées, {{removed}} supprimées",
        EditWords::ShowUnchangedOne => "Afficher {{count}} ligne inchangée",
        EditWords::ShowUnchangedOther => "Afficher {{count}} lignes inchangées",
        EditWords::Cut => "Affichage des {{shown}} premières lignes de ces différences",
        EditWords::LineAdded => "Ajoutée",
        EditWords::LineRemoved => "Supprimée",
        EditWords::LineContext => "Inchangée",
        EditWords::NoNewline => "Pas de saut de ligne à la fin du fichier",
        EditWords::LineText => "{{what}} : {{text}}",
        EditWords::LineNumbered => "{{what}}, ligne {{line}} : {{text}}",
    }
}
