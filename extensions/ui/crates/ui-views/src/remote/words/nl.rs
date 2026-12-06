//! The remote control page's words in Dutch.

use super::RemoteWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: RemoteWords) -> &'static str {
    match key {
        RemoteWords::Title => "Bediening op afstand",
        RemoteWords::Description => {
            "Gebruik de app vanaf je telefoon. De telefoon praat met deze computer via je instantie, end-to-end versleuteld: de instantie geeft alleen door wat ze niet kan lezen."
        },
        RemoteWords::Loading => "Bediening op afstand laden",
        RemoteWords::Unavailable => "Bediening op afstand is nu niet beschikbaar: {{reason}}",
        RemoteWords::Offline => {
            "Je bent offline: bediening op afstand komt terug zodra je weer verbinding hebt."
        },
        RemoteWords::ToggleTitle => "Gekoppelde telefoons laten verbinden",
        RemoteWords::ToggleOff => {
            "Standaard uit. Zolang het aan staat, houdt de app een uitgaande verbinding met de actieve instantie."
        },
        RemoteWords::ToggleOn => {
            "Aan. Een gekoppelde telefoon kan deze computer bereiken zolang de app open is."
        },
        RemoteWords::ConfirmTitle => "Bediening op afstand aanzetten?",
        RemoteWords::ConfirmText => {
            "Een telefoon die je koppelt kan je sessies lezen en schrijven, prompts sturen, de agent en het model wijzigen en toestemmingsverzoeken en vragen beantwoorden, alsof het deze computer is. Hij kan geen terminals openen, geen shellopdrachten uitvoeren en niet rechtstreeks bestanden schrijven. Je kunt een telefoon altijd intrekken."
        },
        RemoteWords::ConfirmOn => "Aanzetten",
        RemoteWords::Cancel => "Annuleren",
        RemoteWords::RelayTitle => "Verbinding",
        RemoteWords::RelayOff => "Uit",
        RemoteWords::RelayIdle => "Wachten op een actieve instantie waarbij je bent aangemeld",
        RemoteWords::RelayConnecting => "Verbinden met {{instance}}…",
        RemoteWords::RelayConnected => "Verbonden via {{instance}}",
        RemoteWords::RelayUnreachable => {
            "Kan de relay van {{instance}} niet bereiken; opnieuw proberen"
        },
        RemoteWords::RelayRefused => "{{instance}} weigerde bediening op afstand; opnieuw proberen",
        RemoteWords::RelayInsecure => "De beveiligde opslag van dit apparaat is vergrendeld",
        RemoteWords::RelayNotOffered => "{{instance}} biedt geen bediening op afstand.",
        RemoteWords::ReasonNoRelay => "Deze instantie draait geen relay.",
        RemoteWords::ReasonPolicy => "Je organisatie heeft het uitgezet.",
        RemoteWords::ReasonSignedOut => "Meld je aan bij de instantie om het te gebruiken.",
        RemoteWords::Retry => "Opnieuw proberen",
        RemoteWords::Pair => "Een telefoon koppelen",
        RemoteWords::PairText => {
            "Scan deze code met de app op je telefoon, aangemeld bij {{instance}}, of typ de code onder Code handmatig invoeren. Hij werkt één keer."
        },
        RemoteWords::PairQr => "Koppelcode",
        RemoteWords::PairCode => "Code om te typen: {{code}}",
        RemoteWords::PairCodeTitle => "Code om te typen",
        RemoteWords::PairExpires => "Werkt nog {{time}}",
        RemoteWords::PairExpired => "Deze code is verlopen. Maak een nieuwe.",
        RemoteWords::PairRefresh => "Nieuwe code",
        RemoteWords::PairCreating => "Koppelcode maken",
        RemoteWords::PairFailed => "De app kon geen koppelcode maken: {{reason}}",
        RemoteWords::PairRefused => "{{instance}} laat je geen telefoons koppelen.",
        RemoteWords::PairClose => "Klaar",
        RemoteWords::PairCopy => "Code kopiëren",
        RemoteWords::PairCopied => "Gekopieerd",
        RemoteWords::PairSteps => "Op je telefoon",
        RemoteWords::PairStepOpen => "1. Open de app en meld je aan bij {{instance}}.",
        RemoteWords::PairStepScan => "2. Kies Koppelen met een computer en scan de code.",
        RemoteWords::PairStepCompare => {
            "3. Controleer of de telefoon de sleutel van deze computer hieronder toont."
        },
        RemoteWords::DevicesTitle => "Gekoppelde telefoons",
        RemoteWords::DevicesEmpty => "Er is nog geen telefoon met deze computer gekoppeld.",
        RemoteWords::Online => "Verbonden",
        RemoteWords::OfflineDevice => "Niet verbonden",
        RemoteWords::LastSeen => "Laatst gezien {{time}}",
        RemoteWords::NeverSeen => "Niet gezien sinds het koppelen",
        RemoteWords::Paired => "Gekoppeld {{time}}",
        RemoteWords::Ios => "iPhone",
        RemoteWords::Android => "Android",
        RemoteWords::OtherPlatform => "Telefoon",
        RemoteWords::Rename => "Naam wijzigen",
        RemoteWords::RenameField => "Naam van {{name}}",
        RemoteWords::RenameSave => "Opslaan",
        RemoteWords::RenameEmpty => "Geef de telefoon een naam.",
        RemoteWords::Revoke => "Intrekken",
        RemoteWords::RevokeTitle => "{{name}} intrekken?",
        RemoteWords::RevokeText => {
            "De telefoon wordt meteen losgekoppeld en moet opnieuw gekoppeld worden om te verbinden."
        },
        RemoteWords::RevokeAll => "Alles intrekken",
        RemoteWords::RevokeAllTitle => "Alle telefoons intrekken?",
        RemoteWords::RevokeAllText => {
            "Alle {{count}} telefoons worden meteen losgekoppeld en moeten opnieuw gekoppeld worden om te verbinden."
        },
        RemoteWords::SecurityTitle => "Beveiliging",
        RemoteWords::Fingerprint => "Sleutel van deze computer: {{fingerprint}}",
        RemoteWords::FingerprintHint => {
            "Bij het koppelen toont de telefoon dezelfde sleutel. Wijkt hij af, stop dan en koppel niet."
        },
        RemoteWords::CanDo => {
            "Een telefoon kan je sessies lezen en schrijven, prompts sturen, de agent en het model wijzigen en toestemmingsverzoeken en vragen beantwoorden."
        },
        RemoteWords::CannotDo => {
            "Hij kan geen terminals openen, geen shellopdrachten uitvoeren en niet rechtstreeks bestanden schrijven."
        },
        RemoteWords::KeyChangedTitle => "De sleutel van {{name}} is gewijzigd",
        RemoteWords::KeyChangedText => {
            "De telefoon bewijst niet meer dat hij de gekoppelde is en kan dus niet verbinden. Trek hem in en koppel hem opnieuw als je hem zelf hebt gereset."
        },
        RemoteWords::KeyChangedAck => "Begrepen",
        RemoteWords::LiveTitle => "Een telefoon bedient een sessie",
        RemoteWords::LiveOne => "{{name}} bedient {{session}}",
        RemoteWords::LiveOpen => "Sessie openen",
        RemoteWords::StopSharing => "Stoppen met delen",
        RemoteWords::CmdToggle => "Bediening op afstand aan- of uitzetten",
        RemoteWords::CmdConfirm => "Aanzetten van bediening op afstand bevestigen",
        RemoteWords::CmdCancel => "Vraag over bediening op afstand annuleren",
        RemoteWords::CmdRetry => "Bediening op afstand opnieuw verbinden",
        RemoteWords::CmdRefresh => "Nieuwe koppelcode maken",
        RemoteWords::CmdClosePairing => "Koppelcode sluiten",
        RemoteWords::CmdCopy => "Koppelcode kopiëren",
        RemoteWords::CmdRename => "Telefoon hernoemen",
        RemoteWords::CmdSaveRename => "Naam van de telefoon opslaan",
        RemoteWords::CmdCancelRename => "Hernoemen annuleren",
        RemoteWords::CmdRevoke => "Telefoon intrekken",
        RemoteWords::CmdRevokeAll => "Alle telefoons intrekken",
        RemoteWords::CmdConfirmRevoke => "Intrekken bevestigen",
        RemoteWords::CmdCancelRevoke => "Telefoon behouden",
        RemoteWords::CmdAcknowledge => "Sleutelwaarschuwing sluiten",
        RemoteWords::CmdOpenShared => "Gedeelde sessie openen",
        RemoteWords::CmdStopSharing => "Stoppen met het delen van de sessie",
        RemoteWords::PairTextUnnamed => {
            "Scan deze code met de app op je telefoon, aangemeld bij je instantie, of typ de code onder Code handmatig invoeren. Hij werkt één keer."
        },
        RemoteWords::PairStepOpenUnnamed => "1. Open de app en meld je aan bij je instantie.",
        RemoteWords::RelayConnectingUnnamed => "Verbinden met je instantie…",
        RemoteWords::RelayConnectedUnnamed => "Verbonden via je instantie",
        RemoteWords::RelayNotOfferedUnnamed => "Deze instantie biedt geen bediening op afstand.",
        RemoteWords::PairRefusedUnnamed => {
            "Deze instantie staat niet toe dat je telefoons koppelt."
        },
        RemoteWords::RelayUnreachableUnnamed => {
            "De relay van je instantie is onbereikbaar; opnieuw proberen"
        },
        RemoteWords::RelayRefusedUnnamed => {
            "Je instantie weigerde bediening op afstand; opnieuw proberen"
        },
        RemoteWords::UnavailableTitle => "Bediening op afstand is nu niet beschikbaar",
        RemoteWords::PairNeedsRelay => {
            "Koppelen wordt mogelijk zodra bediening op afstand met je instantie verbonden is."
        },
        RemoteWords::DevicesEmptyTitle => "Geen gekoppelde telefoons",
        RemoteWords::LogTitle => "Verbindingslogboek",
        RemoteWords::LogEmptyTitle => "Nog geen verbindingen",
        RemoteWords::LogEmpty => {
            "Elke keer dat een gekoppelde telefoon verbinding maakt, verbreekt of wordt geweigerd, staat het hier."
        },
        RemoteWords::LogMore => "Meer tonen",
        RemoteWords::CmdShowMoreLog => "Het hele verbindingslogboek tonen",
        RemoteWords::LogPaired => "{{name}} gekoppeld",
        RemoteWords::LogConnected => "{{name}} maakte verbinding",
        RemoteWords::LogDisconnected => "{{name}} verbrak de verbinding",
        RemoteWords::LogRevoked => "{{name}} ingetrokken",
        RemoteWords::LogRefused => "{{name}} geweigerd",
        RemoteWords::LogOnce => "{{line}}, {{at}}",
        RemoteWords::LogTimes => "{{line}} {{count}} keer, {{from}} – {{to}}",
        RemoteWords::LogStamp => "{{date}}, {{time}}",
        RemoteWords::LogAm => "a.m.",
        RemoteWords::LogPm => "p.m.",
        RemoteWords::IndicatorOne => "{{name}} is verbonden",
        RemoteWords::IndicatorMany => "{{count}} telefoons zijn verbonden",
    }
}
