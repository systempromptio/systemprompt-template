//! What went wrong on the phone, in Dutch.

use super::FaultWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: FaultWords) -> &'static str {
    match key {
        FaultWords::CredentialRefused => {
            "De instantie accepteert deze aanmelding niet meer. Meld je opnieuw aan."
        },
        FaultWords::Forbidden => "De instantie staat je dit niet toe.",
        FaultWords::PolicyDenied => {
            "Een beleid van de instantie heeft dit geweigerd. Vraag het je beheerder."
        },
        FaultWords::NotFound => "De instantie heeft dit niet meer.",
        FaultWords::Limit => "Een limiet van de instantie heeft dit geweigerd.",
        FaultWords::BelowMinimumVersion => {
            "Deze app is ouder dan de instantie accepteert. Werk de app bij."
        },
        FaultWords::Network => "De instantie is niet bereikbaar.",
        FaultWords::ProtocolStatus => "De instantie antwoordde met een fout ({{status}}).",
        FaultWords::Protocol => {
            "De instantie antwoordde op een manier die deze app niet kan lezen."
        },
        FaultWords::NoSecureStorage => {
            "Dit apparaat heeft geen beveiligde opslag waarin de app een aanmelding kan bewaren."
        },
        FaultWords::SignedOut => "Je bent afgemeld. Meld je opnieuw aan.",
        FaultWords::NotOnPhone => "De instantie biedt dit niet aan op de telefoon.",
        FaultWords::AddressUnusable => {
            "Dat is geen adres. Typ het adres van de instantie, zoals acme.systemprompt.io."
        },
        FaultWords::NotAnInstance => {
            "Op dat adres antwoordt geen instantie. Controleer het en probeer het opnieuw."
        },
        FaultWords::Unreachable => {
            "De instantie is niet bereikbaar. Controleer de verbinding en probeer het opnieuw."
        },
        FaultWords::Incompatible => {
            "Deze app kan zich niet bij die instantie aanmelden. Werk de app bij."
        },
        FaultWords::Locked => {
            "Je organisatie beperkt deze telefoon tot {{instance}}. Meld je daar aan."
        },
        FaultWords::OutOfStep => "De aanmelding liep uit de pas. Begin opnieuw.",
        FaultWords::ForeignRedirect => "De browser kwam van ergens anders terug. Begin opnieuw.",
        FaultWords::SignInRefused => {
            "De instantie weigerde de aanmelding. Probeer het opnieuw of vraag het je beheerder."
        },
        FaultWords::CodeExpired => {
            "Die code is verlopen of al gebruikt. Vraag een nieuwe code aan en probeer het opnieuw."
        },
        FaultWords::CodeRejected => {
            "Die code is nooit uitgegeven. Controleer de code en probeer het opnieuw."
        },
        FaultWords::RateLimited => "Te veel pogingen. Wacht een minuut en probeer het opnieuw.",
        FaultWords::Passkey => {
            "De aanmelding met passkey is niet voltooid. Gebruik in plaats daarvan de browser."
        },
        FaultWords::Vault => "Deze telefoon kon de aanmelding niet veilig bewaren.",
        FaultWords::NothingKept => "Er is niets bewaard om te herstellen. Meld je aan.",
        FaultWords::CertificateRefused => {
            "Het certificaat van de instantie is geweigerd. Vraag het je beheerder."
        },
        FaultWords::PolicyUnsigned => {
            "Het beleid van de instantie droeg zijn handtekening niet. Vraag het je beheerder."
        },
        FaultWords::PolicyUnreadable => {
            "Deze app kan het beleid van de instantie niet lezen. Werk de app bij."
        },
        FaultWords::PolicyRefused => {
            "De instantie weigerde haar beleid te sturen. Meld je opnieuw aan of vraag het je beheerder."
        },
        FaultWords::ModesUnknown => {
            "De instantie kon niet zeggen wat deze telefoon mag doen. Probeer het opnieuw."
        },
        FaultWords::KeyNotKept => {
            "Deze telefoon kon de sleutel van de instantie niet veilig bewaren."
        },
        FaultWords::PolicyStale => {
            "De instantie is niet bereikbaar; het laatst ontvangen beleid geldt."
        },
        FaultWords::AttachmentUploading => {
            "Een bijlage wordt nog geüpload. Verstuur wanneer dat klaar is."
        },
        FaultWords::AttachmentRefused => "Een bijlage is geweigerd. Verwijder die om te versturen.",
        FaultWords::AttachmentsFirstOnly => "Bijlagen gaan alleen met het eerste bericht mee.",
        FaultWords::AgentStopped => "De agent stopte voordat hij klaar was.",
        FaultWords::AgentNotStarted => "De instantie kon de agent niet in zijn sandbox starten.",
        FaultWords::AgentTimedOut => "De agent antwoordde niet op tijd.",
        FaultWords::WroteTooMuch => "De agent schreef meer dan de sessie toestaat.",
        FaultWords::SessionError => "De sessie stopte met een fout.",
        FaultWords::RemoteUserAtLimit => {
            "Je hebt al zoveel externe sessies als toegestaan; beëindig er een om een nieuwe te starten."
        },
        FaultWords::RemoteNodeAtLimit => {
            "De instantie draait zoveel externe sessies als ze kan; probeer het zo opnieuw."
        },
        FaultWords::RemoteNotRunning => "Deze sessie draait niet meer.",
        FaultWords::RemoteOtherNode => {
            "Deze sessie staat op een andere server van de instantie; probeer het zo opnieuw."
        },
        FaultWords::NoReply => "De sessie eindigde zonder antwoord.",
        FaultWords::RunsNotOnPhone => "Runs kunnen niet vanaf de telefoon worden gestart.",
        FaultWords::RemoteNotEnabled => "Runs op afstand zijn op deze instantie niet ingeschakeld.",
        FaultWords::NoSandbox => "De instantie heeft geen sandbox om in te draaien.",
        FaultWords::RemoteOffByInstance => "De instantie heeft runs op afstand uitgeschakeld.",
        FaultWords::RemoteOffByAdmin => "Je beheerder heeft runs op afstand uitgeschakeld.",
        FaultWords::RunStarted => "De run is gestart.",
        FaultWords::DictationUnavailable => "Dicteren is op deze telefoon niet beschikbaar.",
        FaultWords::DictationNoMic => {
            "Dicteren heeft de microfoon nodig. Sta die toe in de instellingen van de telefoon."
        },
        FaultWords::PushTokenUnusable => {
            "De telefoon gaf een pushtoken dat de app niet kan gebruiken."
        },
    }
}
