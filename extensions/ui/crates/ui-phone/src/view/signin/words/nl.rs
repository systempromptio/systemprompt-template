//! The sign-in card's lapse and refusal words in Dutch.

use super::PhoneSignInWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: PhoneSignInWords) -> &'static str {
    match key {
        PhoneSignInWords::LapsedTitle => "De sessie is beëindigd",
        PhoneSignInWords::LapsedBody => {
            "{{instance}} heeft de aanmelding van deze telefoon beëindigd. Meld je opnieuw aan om verder te gaan."
        },
        PhoneSignInWords::SignInAgain => "Opnieuw aanmelden",
        PhoneSignInWords::OtherInstance => "Andere instantie gebruiken",
        PhoneSignInWords::DeniedTitle => "Dit account kan hier niet aanmelden",
        PhoneSignInWords::DeniedBody => {
            "{{instance}} heeft de aanmelding geweigerd. Vraag je beheerder om toegang."
        },
        PhoneSignInWords::SignIn => "Aanmelden",
        PhoneSignInWords::TypeAddress => "Typ het adres van de instantie van je organisatie.",
        PhoneSignInWords::InstanceAddress => "Adres van de instantie",
        PhoneSignInWords::Continue => "Doorgaan",
        PhoneSignInWords::Managed => {
            "Je organisatie beheert deze telefoon. Hij meldt zich aan bij {{address}}."
        },
        PhoneSignInWords::Stopped => "Aanmelden gestopt",
        PhoneSignInWords::PairingCode => "Koppelcode",
        PhoneSignInWords::TypeCodeInstead => "De code typen",
        PhoneSignInWords::EnterPairingCode => "Voer de koppelcode in",
        PhoneSignInWords::CameraReason => {
            "De camera leest de code die je computer toont. Verder wordt niets bewaard van wat hij ziet."
        },
        PhoneSignInWords::UseCamera => "De camera gebruiken",
        PhoneSignInWords::PointCamera => "Richt de camera op de code op je computer.",
        PhoneSignInWords::Scanning => "Scannen",
        PhoneSignInWords::CameraOff => "De camera staat uit voor deze app",
        PhoneSignInWords::TypeShownCode => "Typ de code die je computer toont.",
        PhoneSignInWords::Back => "Terug",
        PhoneSignInWords::OpenDevices => {
            "Open op je computer Apparaten op de instantie en typ of scan de code die wordt getoond."
        },
        PhoneSignInWords::ScanCode => "De code scannen",
        PhoneSignInWords::ContinueInBrowser => "Doorgaan in de browser",
        PhoneSignInWords::UsePairingCode => "Een koppelcode gebruiken",
        PhoneSignInWords::SignInTo => "Aanmelden bij {{instance}}",
        PhoneSignInWords::ChooseHow => "Kies hoe je je aanmeldt.",
        PhoneSignInWords::FinishInBrowser => "Rond af in de browser",
        PhoneSignInWords::BrowserBody => {
            "Meld je aan bij {{instance}} in het browservenster. Dit scherm gaat verder zodra het terugkomt."
        },
        PhoneSignInWords::WaitingBrowser => "Wachten op de browser",
        PhoneSignInWords::OpenBrowserAgain => "De browser opnieuw openen",
        PhoneSignInWords::SigningInAgain => "Je wordt opnieuw aangemeld",
        PhoneSignInWords::RestoringBody => {
            "De aanmelding bij {{instance}} die deze telefoon bewaart, wordt geopend."
        },
        PhoneSignInWords::Restoring => "Aanmelding herstellen",
        PhoneSignInWords::SignOut => "Afmelden",
        PhoneSignInWords::NotSecureTitle => "Dit adres is niet veilig",
        PhoneSignInWords::NotSecureBody => {
            "{{address}} gebruikt onversleuteld HTTP en dat staat deze app niet toe. Gebruik het https-adres van de instantie."
        },
        PhoneSignInWords::OtherAddress => "Een ander adres gebruiken",
        PhoneSignInWords::CertificateTitle => "Het certificaat van de instantie is geweigerd",
        PhoneSignInWords::CertificateBody => {
            "Deze telefoon vertrouwt het certificaat van {{address}} niet. Vraag je beheerder en probeer het daarna opnieuw."
        },
        PhoneSignInWords::TryAgain => "Opnieuw proberen",
        PhoneSignInWords::TooOld => {
            "Deze app is te oud voor de instantie. Werk de app bij en meld je daarna aan."
        },
        PhoneSignInWords::Missing => {
            "Deze app heeft niet wat de instantie op de telefoon nodig heeft: {{missing}}. Werk de app bij en meld je daarna aan."
        },
        PhoneSignInWords::CannotSignInHere => "Deze app kan zich hier niet aanmelden",
        PhoneSignInWords::WorkspaceNotLoaded => "Je werkruimte is niet geladen",
        PhoneSignInWords::FirstSyncFailed => "De eerste synchronisatie is mislukt",
        PhoneSignInWords::NotAvailable => "Aanmelden is niet beschikbaar",
        PhoneSignInWords::PhoneCannot => "Deze telefoon kan zich niet aanmelden",
        PhoneSignInWords::AskOrSupported => {
            "Vraag je beheerder of gebruik een ondersteund apparaat."
        },
        PhoneSignInWords::GettingWorkspace => "Je werkruimte ophalen",
        PhoneSignInWords::ReadingAllowed => "Lezen wat deze instantie je op de telefoon laat doen.",
        PhoneSignInWords::Syncing => "Synchroniseren",
        PhoneSignInWords::Dismiss => "Sluiten",
        PhoneSignInWords::TrustTitle => "Deze instantie vertrouwen",
        PhoneSignInWords::KeyChanged => "De sleutel van de instantie is gewijzigd",
        PhoneSignInWords::KeyChangedCause => {
            "De ondertekeningssleutel van deze instantie is gewijzigd. Dat kan betekenen dat de instantie opnieuw is geïnstalleerd of dat iets haar onderschept."
        },
        PhoneSignInWords::KeyChangedNext => {
            "Vertrouw haar alleen als je beheerder zegt dat de sleutel is vervangen."
        },
        PhoneSignInWords::OfferedKey => "Aangeboden sleutel",
        PhoneSignInWords::TrustedKey => "Vertrouwde sleutel",
        PhoneSignInWords::KeyBody => {
            "{{instance}} ondertekent het beleid dat ze verstuurt met deze sleutel. Vertrouw haar als ze overeenkomt met de vingerafdruk die je van je beheerder kreeg."
        },
        PhoneSignInWords::Trust => "Vertrouwen",
        PhoneSignInWords::Cancel => "Annuleren",
        PhoneSignInWords::TrustNewKey => "De nieuwe sleutel vertrouwen",
        PhoneSignInWords::UpdateTitle => "Werk deze app bij om je aan te melden",
        PhoneSignInWords::ThisApp => "Deze app",
        PhoneSignInWords::Accepts => "De instantie accepteert",
        PhoneSignInWords::GetUpdate => "De update ophalen",
        PhoneSignInWords::AskForUpdate => "Vraag je beheerder om de update.",
        PhoneSignInWords::CheckAgain => "Opnieuw controleren",
        PhoneSignInWords::UpdateBodyUnnamed => {
            "Deze instantie heeft een nieuwere versie van deze app nodig."
        },
        PhoneSignInWords::UpdateBody => {
            "{{instance}} heeft een nieuwere versie van deze app nodig."
        },
        PhoneSignInWords::OrLater => "{{floor}} of later",
        PhoneSignInWords::NamedValue => "{{name}}: {{value}}",
    }
}
