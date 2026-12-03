//! What the Settings section says in Dutch.

use super::SettingsSay;

#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
pub(super) const fn text(key: SettingsSay) -> &'static str {
    match key {
        SettingsSay::SecAccount => "Account en instantie",
        SettingsSay::SecModels => "Modellen en providers",
        SettingsSay::SecAgents => "Agents en vaardigheden",
        SettingsSay::SecServers => "MCP-servers",
        SettingsSay::SecPermissions => "Machtigingsregels",
        SettingsSay::SecAppearance => "Weergave",
        SettingsSay::SecNotifications => "Meldingen",
        SettingsSay::SecShortcuts => "Toetsenbordsneltoetsen",
        SettingsSay::SecUpdates => "Updates",
        SettingsSay::SecAbout => "Over",
        SettingsSay::ThisWindow => "dit venster",
        SettingsSay::ThisPhone => "deze telefoon",
        SettingsSay::NoModels => {
            "De modellen die de instantie aanbiedt, staan nog niet op {{device}}. Elke agent gebruikt het model dat de instantie toewijst."
        },
        SettingsSay::NoDefaultModel => "Op {{device}} kan nog geen standaardmodel worden gekozen.",
        SettingsSay::NoAgents => "De agents van de instantie staan nog niet op {{device}}.",
        SettingsSay::NoDefaultAgent => {
            "Op {{device}} kan nog geen standaardagent worden gekozen. Kies de agent wanneer je een chat begint."
        },
        SettingsSay::NoServers => {
            "MCP-servers draaien op de instantie of op een computer, nooit op {{device}}. De lijst van de instantie bereikt {{device}} nog niet."
        },
        SettingsSay::NoPolicy => {
            "Het beleid wordt op de instantie ingesteld en staat nog niet op {{device}}."
        },
        SettingsSay::NoApprovalDefault => {
            "Het beleid van de instantie bepaalt wat een toolaanroep doet; dat kan op {{device}} niet worden gewijzigd."
        },
        SettingsSay::NoScheme => "Het kleurenschema kan op {{device}} nog niet worden gewijzigd.",
        SettingsSay::NoColourTheme => "Het kleurthema kan op {{device}} nog niet worden gewijzigd.",
        SettingsSay::NoTextSize => "De lettergrootte kan op {{device}} nog niet worden gewijzigd.",
        SettingsSay::NoMotion => {
            "Beweging volgt op {{device}} de instelling van het systeem en kan hier nog niet worden gewijzigd."
        },
        SettingsSay::NoLanguage => {
            "De taal volgt op {{device}} die van het systeem en kan hier nog niet worden gewijzigd."
        },
        SettingsSay::NoPush => "Meldingen van de app bereiken {{device}} niet.",
        SettingsSay::NoCategories => {
            "Alle soorten meldingen komen samen op {{device}} aan; een keuze maken kan nog niet."
        },
        SettingsSay::NoInstances => {
            "De instanties die {{device}} kent, konden niet worden getoond."
        },
        SettingsSay::NoAddInstance => {
            "Op {{device}} wordt één instantie tegelijk bewaard. Meld je af en meld je daarna aan bij de andere instantie."
        },
        SettingsSay::NoClipboard => "Kopiëren is op {{device}} nog niet beschikbaar.",
        SettingsSay::NoLicences => {
            "De opensourcelicenties zijn nog niet meegeleverd voor {{device}}."
        },
        SettingsSay::NoStore => {
            "De winkelpagina kan nog niet vanaf {{device}} worden geopend. Werk de app bij via de winkel zelf."
        },
        SettingsSay::Offline => {
            "De instantie is vanaf {{device}} niet bereikbaar. Controleer de verbinding en probeer het opnieuw."
        },
        SettingsSay::SignedOut => "Er is geen account aangemeld op {{device}}.",
        SettingsSay::NotKept => {
            "De keuze kon niet op {{device}} worden bewaard; de vorige is teruggezet."
        },
        SettingsSay::BadAddress => {
            "Voer het adres van een instantie in, zoals acme.example, om die vanaf {{device}} te bereiken."
        },
        SettingsSay::NoInstance => {
            "Geen instantie antwoordde {{device}} op dat adres. Controleer het en probeer het opnieuw."
        },
        SettingsSay::SignOutFailed => {
            "De sessie op {{device}} kon niet worden beëindigd. Probeer het opnieuw."
        },
        SettingsSay::DeviceRefused => "Het systeem weigerde het verzoek op {{device}}.",
        SettingsSay::Unread => "Dit kon op {{device}} niet worden gelezen. Probeer het opnieuw.",
        SettingsSay::NotSaved => "Wijziging niet opgeslagen",
        SettingsSay::NotCopied => "Diagnose niet gekopieerd",
        SettingsSay::NotOpened => "Kon niet openen",
        SettingsSay::NotAllowed => "Meldingen niet ingeschakeld",
        SettingsSay::Diagnostics => {
            "Versie {{version}}\nBuild {{build}}\nKern {{core}}\nInstantie {{instance}}"
        },
    }
}
