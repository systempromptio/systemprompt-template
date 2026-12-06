//! The window's own words in Dutch.

use super::HostWords;

#[must_use]
pub(super) const fn text(key: HostWords) -> &'static str {
    match key {
        HostWords::Palette => "Opdrachtenpalet",
        HostWords::GroupGeneral => "Algemeen",
        HostWords::GroupSettings => "Instellingen",
        HostWords::GroupView => "Weergave",
        HostWords::ChooseModel => "Model kiezen",
        HostWords::SettingsSection => "Instellingen: {{section}}",
        HostWords::LightScheme => "Het lichte schema gebruiken",
        HostWords::DarkScheme => "Het donkere schema gebruiken",
        HostWords::SignOut => "Afmelden",
        HostWords::PaneBack => "Werkpaneel: Terug",
        HostWords::PaneForward => "Werkpaneel: Vooruit",
        HostWords::PaneClose => "Werkpaneel: Sluiten",
        HostWords::Open => "Openen",
        HostWords::SendFailed => "Een bericht is niet verstuurd",
        HostWords::CompactFailed => "De sessie is niet ingekort",
        HostWords::DeleteFailed => "De sessie is niet verwijderd",
        HostWords::RevertFailed => "De sessie is niet teruggedraaid",
        HostWords::RestoreFailed => "De sessie is niet hersteld",
        HostWords::RenameFailed => "De sessie is niet hernoemd",
        HostWords::SignOutFailed => "Afmelden is niet voltooid",
        HostWords::PrefsNotSaved => "Je vensterinstellingen zijn niet bewaard",
        HostWords::FormFailed => "Het formulier is niet verstuurd",
        HostWords::LogsNotShown => "De logmap is niet geopend",
        HostWords::DriveConflict => "Een Drive-bestand is op twee plekken gewijzigd",
        HostWords::ConflictWords => {
            "{{path}} is hier en op de instantie gewijzigd. De andere kopie is bewaard als {{sibling}}."
        },
        HostWords::Restart => "Opnieuw starten",
        HostWords::Download => "Downloaden",
        HostWords::TryAgain => "Opnieuw proberen",
        HostWords::UpToDate => "Je bent bijgewerkt",
        HostWords::UpdateCheckFailed => "De controle op updates is niet voltooid",
        HostWords::UpdateDownloadFailed => "De update is niet gedownload",
        HostWords::UpdateInstallFailed => "De update is niet geïnstalleerd",
        HostWords::VersionCurrent => "Versie {{version}} van deze app is actueel.",
        HostWords::VersionReady => "Versie {{version}} is klaar",
        HostWords::VersionAvailable => "Versie {{version}} is beschikbaar",
        HostWords::UpdatedTo => "Bijgewerkt naar {{version}}",
        HostWords::TrayShow => "{{app}} tonen",
        HostWords::TrayNewSession => "Nieuwe sessie",
        HostWords::TrayQuit => "{{app}} afsluiten",
        HostWords::TrayRunningOne => "{{count}} sessie actief",
        HostWords::TrayRunningOther => "{{count}} sessies actief",
        HostWords::TrayAwaiting => "wacht op je goedkeuring",
        HostWords::TrayUnreadOne => "{{count}} ongelezen melding",
        HostWords::TrayUnreadOther => "{{count}} ongelezen meldingen",
        HostWords::ChooseFolder => "Map kiezen",
        HostWords::TrayTooltip => "{{app}}: {{status}}",
        HostWords::FailureCause => "{{app}} kon niet starten: {{cause}}.",
        HostWords::FailureArguments => "de startargumenten werden niet begrepen ({{detail}})",
        HostWords::FailureData => "de gegevens konden niet worden geopend ({{detail}})",
        HostWords::FailureDriver => "het teststuurprogramma kon niet starten ({{detail}})",
        HostWords::FailureWindow => "het venster kon niet worden geopend ({{detail}})",
        HostWords::FailureLogAt => "Het logboek staat in {{folder}}.",
        HostWords::FailureNoLog => {
            "Er kon geen logbestand worden geschreven; de oorzaak hierboven is alles wat er is."
        },
        HostWords::FailureOpenLog => "Logmap openen",
        HostWords::FailureQuit => "Afsluiten",
    }
}
