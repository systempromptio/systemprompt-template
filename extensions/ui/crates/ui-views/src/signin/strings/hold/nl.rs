//! The sign-in holds' words and the flow's command names in Dutch.

use super::HoldWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: HoldWords) -> &'static str {
    match key {
        HoldWords::CmdBegin => "Beginnen met inloggen",
        HoldWords::CmdSubmit => "Het adres van de instantie controleren",
        HoldWords::CmdChoose => "Inloggen bij de geselecteerde instantie",
        HoldWords::CmdBrowser => "De inlogpagina openen",
        HoldWords::CmdCopy => "De inlogcode kopiëren",
        HoldWords::CmdBack => "Een stap teruggaan",
        HoldWords::CmdRetry => "Opnieuw proberen in te loggen",
        HoldWords::CmdContinue => "De app openen",
        HoldWords::CmdChooseBrowser => "Inloggen met de browser",
        HoldWords::CmdChoosePasskey => "Inloggen met een passkey",
        HoldWords::CmdChoosePairing => "Inloggen met een koppelcode",
        HoldWords::CmdScan => "De koppelcode scannen",
        HoldWords::CmdType => "De koppelcode typen",
        HoldWords::CmdSubmitCode => "De koppelcode controleren",
        HoldWords::CmdTrust => "De sleutel van de instantie vertrouwen",
        HoldWords::CmdSignOut => "Uitloggen",
        HoldWords::CmdUpdate => "De app-update ophalen",
        HoldWords::CmdCancel => "De aanmelding in de browser annuleren",
        HoldWords::CmdFinish => "Voltooien met deze instantie",
        HoldWords::Managed => "De instantie van je organisatie",
        HoldWords::ManagedBody => {
            "Je organisatie beheert dit apparaat en heeft ingesteld bij welke instantie het inlogt."
        },
        HoldWords::Restoring => "Je wordt opnieuw ingelogd",
        HoldWords::Opening => "Inloggen wordt geopend",
        HoldWords::OptionsBody => "Kies hoe je inlogt. Je wachtwoord gaat nooit via deze app.",
        HoldWords::Passkey => "Een passkey gebruiken",
        HoldWords::Pairing => "Een koppelcode gebruiken",
        HoldWords::PairingTitle => "Deze telefoon koppelen",
        HoldWords::CameraBody => {
            "De camera leest de koppelcode die je instantie toont. Niets van wat hij ziet wordt bewaard of verstuurd."
        },
        HoldWords::Scan => "Code scannen",
        HoldWords::ScanAgain => "De camera opnieuw proberen",
        HoldWords::TypeCode => "De code liever typen",
        HoldWords::Scanning => "De camera staat aan",
        HoldWords::ScanningBody => "Richt hem op de koppelcode op de pagina van je instantie.",
        HoldWords::CameraDenied => "Camera niet toegestaan",
        HoldWords::CameraDeniedCause => "Deze app mag de camera niet gebruiken",
        HoldWords::CameraDeniedNext => {
            "Sta de camera toe in de systeeminstellingen of typ de code."
        },
        HoldWords::CodeField => "Koppelcode",
        HoldWords::CodeHint => "De code die je instantie toont, letters en cijfers.",
        HoldWords::CheckCode => "Code controleren",
        HoldWords::CheckingCode => "Code wordt gecontroleerd",
        HoldWords::KeyTitle => "Deze instantie vertrouwen",
        HoldWords::KeyChanged => "De sleutel van de instantie is gewijzigd",
        HoldWords::KeyChangedCause => {
            "De ondertekeningssleutel van deze instantie is gewijzigd. Dat kan betekenen dat de instantie opnieuw is geïnstalleerd of dat iets het verkeer onderschept"
        },
        HoldWords::KeyChangedNext => {
            "Vertrouw hem alleen als je beheerder zegt dat de sleutel is vervangen."
        },
        HoldWords::Offered => "Aangeboden sleutel",
        HoldWords::Pinned => "Vertrouwde sleutel",
        HoldWords::Trust => "Vertrouwen",
        HoldWords::TrustNew => "De nieuwe sleutel vertrouwen",
        HoldWords::SignOut => "Uitloggen",
        HoldWords::Sync => "Je beleid wordt opgehaald",
        HoldWords::SyncFailed => "Beleid niet ontvangen",
        HoldWords::PinUnwritable => "Sleutel niet bewaard",
        HoldWords::BuildRefused => "Deze app mist functies",
        HoldWords::SignedOut => "Je bent uitgelogd. Log opnieuw in om verder te gaan.",
        HoldWords::CredentialRefused => {
            "De instantie accepteert de inloggegevens van deze telefoon niet meer. Log opnieuw in."
        },
        HoldWords::Options => "Inloggen bij {{instance}}",
        HoldWords::RestoringBody => "Je sessie met {{instance}} wordt hersteld.",
        HoldWords::KeyBody => {
            "{{instance}} ondertekent het beleid dat het verstuurt met deze sleutel. Vertrouw hem als hij overeenkomt met de vingerafdruk die je beheerder je gaf."
        },
        HoldWords::KeyLine => "{{which}}: {{fingerprint}}",
        HoldWords::Syncing => "Het beleid van {{instance}} voor deze telefoon wordt opgehaald.",
        HoldWords::BuildRefusedBody => {
            "{{instance}} vereist functies die deze versie niet bevat: {{missing}}"
        },
        HoldWords::BuildRefusedNext => {
            "Installeer de versie die je beheerder aanbiedt en log daarna in."
        },
        HoldWords::PinUnwritableCause => {
            "Dit apparaat kon de vertrouwde sleutel niet in de beveiligde opslag bewaren"
        },
        HoldWords::PinUnwritableNext => {
            "Ontgrendel of activeer de beveiligde opslag en probeer het opnieuw."
        },
        HoldWords::SyncUnreachable => "De instantie gaf geen antwoord",
        HoldWords::SyncUnreachableNext => "Controleer je verbinding en probeer het opnieuw.",
        HoldWords::SyncBadSignature => {
            "De handtekening van het beleid kwam niet overeen met de vertrouwde sleutel"
        },
        HoldWords::SyncBadSignatureNext => {
            "Probeer het opnieuw; mislukt het weer, vraag het dan aan je beheerder."
        },
        HoldWords::SyncIncompatible => "Het beleid heeft een vorm die deze app niet kan lezen",
        HoldWords::SyncIncompatibleNext => "Werk de app bij en probeer het opnieuw.",
        HoldWords::SyncRefused => "De instantie weigerde het verzoek van deze telefoon",
        HoldWords::SyncRefusedNext => "Log uit en weer in, of vraag het aan je beheerder.",
        HoldWords::SyncService => "De instantie kon niet zeggen welke functies ze toelaat",
        HoldWords::SyncServiceNext => "Probeer het zo meteen opnieuw.",
        HoldWords::SyncPinUnreadable => {
            "De vertrouwde sleutel kon niet uit de beveiligde opslag worden gelezen"
        },
        HoldWords::SyncPinUnreadableNext => "Ontgrendel het apparaat en probeer het opnieuw.",
        HoldWords::PairingWrong => {
            "De instantie kent deze code niet. Controleer hem en probeer het opnieuw."
        },
        HoldWords::PairingExpired => "Deze code is verlopen. Vraag je instantie om een nieuwe.",
        HoldWords::PairingWaitOne => {
            "Te veel pogingen. Wacht {{count}} seconde en probeer het opnieuw."
        },
        HoldWords::PairingWaitOther => {
            "Te veel pogingen. Wacht {{count}} seconden en probeer het opnieuw."
        },
        HoldWords::PairingWaitMinute => {
            "Te veel pogingen. Wacht een minuut en probeer het opnieuw."
        },
    }
}
