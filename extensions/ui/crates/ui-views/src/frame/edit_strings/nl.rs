//! A session's edits' words in Dutch.

use super::EditWords;

#[must_use]
pub(super) const fn text(key: EditWords) -> &'static str {
    match key {
        EditWords::Changes => "Wijzigingen",
        EditWords::ChangedFiles => "Gewijzigde bestanden",
        EditWords::NoChanges => "Geen bestandswijzigingen",
        EditWords::Back => "Terug",
        EditWords::Diff => "Verschillen",
        EditWords::Binary => "Een binair bestand; de wijzigingen worden niet getoond",
        EditWords::NoLines => "Geen regelwijzigingen",
        EditWords::RevertTitle => "Terug naar vóór dit bericht",
        EditWords::RevertBody => {
            "Dit bericht en alle berichten erna worden verborgen en de bestandswijzigingen die ze maakten worden ongedaan gemaakt. Herstellen brengt beide terug tot het volgende bericht wordt verstuurd."
        },
        EditWords::Revert => "Terugdraaien",
        EditWords::Reverted => {
            "Teruggezet naar een eerder bericht. Een bericht versturen maakt dit definitief."
        },
        EditWords::Restore => "Herstellen",
        EditWords::MenuRename => "Naam wijzigen",
        EditWords::RenameTitle => "Sessie hernoemen",
        EditWords::RenameField => "Naam",
        EditWords::Save => "Opslaan",
        EditWords::CmdSignOut => "Uitloggen",
        EditWords::CmdCloseOtherTabs => "De andere tabbladen sluiten",
        EditWords::CmdSessionAction => "De geselecteerde keuze in het sessiemenu gebruiken",
        EditWords::CmdConfirmDelete => "De sessie verwijderen",
        EditWords::CmdCancelDelete => "De sessie behouden",
        EditWords::CmdOpenChange => "Het geselecteerde gewijzigde bestand openen",
        EditWords::CmdCloseChange => "Terug naar de gewijzigde bestanden",
        EditWords::CmdExpandFold => "De geselecteerde ongewijzigde regels tonen",
        EditWords::CmdConfirmRevert => "Terugzetten naar het bericht",
        EditWords::CmdCancelRevert => "Het gesprek behouden",
        EditWords::CmdUnrevert => "De teruggedraaide berichten herstellen",
        EditWords::CmdConfirmRename => "De nieuwe naam opslaan",
        EditWords::CmdCancelRename => "De oude naam behouden",
        EditWords::ChangedFile => "{{path}}, {{added}} toegevoegd, {{removed}} verwijderd",
        EditWords::ShowUnchangedOne => "{{count}} ongewijzigde regel tonen",
        EditWords::ShowUnchangedOther => "{{count}} ongewijzigde regels tonen",
        EditWords::Cut => "De eerste {{shown}} regels van deze verschillen worden getoond",
        EditWords::LineAdded => "Toegevoegd",
        EditWords::LineRemoved => "Verwijderd",
        EditWords::LineContext => "Ongewijzigd",
        EditWords::NoNewline => "Geen regeleinde aan het eind van het bestand",
        EditWords::LineText => "{{what}}: {{text}}",
        EditWords::LineNumbered => "{{what}}, regel {{line}}: {{text}}",
    }
}
