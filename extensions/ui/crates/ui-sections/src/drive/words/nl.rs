//! What the Drive section says in Dutch.

use super::DriveSay;

#[must_use]
pub(super) const fn text(key: DriveSay) -> &'static str {
    match key {
        DriveSay::NotChanged => "De wijziging is niet doorgevoerd",
        DriveSay::NotUploaded => "Het bestand is niet geüpload",
        DriveSay::NotOpened => "Dit kon niet worden geopend",
        DriveSay::NotShared => "Het delen is niet gewijzigd",
        DriveSay::NotCommented => "De opmerking is niet geplaatst",
        DriveSay::NotRestored => "De revisie is niet hersteld",
        DriveSay::NotDownloaded => "Het bestand is niet gedownload",
        DriveSay::Unreachable => {
            "Geen instantie is aangemeld om de Drive te bereiken. Meld je opnieuw aan en probeer het opnieuw."
        },
        DriveSay::NameEmpty => "Geef het een naam.",
        DriveSay::NameSeparator => {
            "Een naam mag geen schuine streep bevatten. Verwijder die en sla opnieuw op."
        },
        DriveSay::IntoItself => {
            "Een map kan niet naar zichzelf worden verplaatst. Kies een andere map."
        },
        DriveSay::NotText => "Dit bestand is geen tekst die deze app kan tonen.",
        DriveSay::FileUnread => "Het gekozen bestand kon niet worden gelezen. Kies het opnieuw.",
        DriveSay::NotSaved => "Het bestand kon daar niet worden geschreven. Kies een andere plek.",
        DriveSay::MissingFile => {
            "De inhoud van dit bestand ontbreekt op de instantie. Een beheerder moet die herstellen."
        },
        DriveSay::CopyOf => "Kopie van {{name}}",
        DriveSay::WithheldHere => "{{what}} is nog niet beschikbaar op dit apparaat.",
        DriveSay::CanUpload => "Een bestand uploaden",
        DriveSay::CanPageView => "De paginaweergave van een kantoordocument",
        DriveSay::CanNewDocument => "Een document maken",
        DriveSay::CanClipboard => "Kopiëren naar het klembord",
        DriveSay::CanSharing => "Delen",
        DriveSay::CanRevisions => "De revisiegeschiedenis",
        DriveSay::CanComments | DriveSay::FactComments => "Opmerkingen",
        DriveSay::CanDownload => "Een bestand downloaden",
        DriveSay::FactAccess => "Toegang",
        DriveSay::FactFolder => "Map",
        DriveSay::FactUpdated => "Bijgewerkt",
        DriveSay::CommentsCount => "{{open}} open, {{resolved}} opgelost",
        DriveSay::LevelView => "Kan bekijken",
        DriveSay::LevelComment => "Kan reageren",
        DriveSay::LevelEdit => "Kan bewerken",
        DriveSay::LevelShare => "Kan delen",
        DriveSay::LevelOwn => "Eigenaar",
    }
}
