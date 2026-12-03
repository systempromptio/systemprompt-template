//! The sign-in flow's words in Dutch.

use super::SignInWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: SignInWords) -> &'static str {
    match key {
        SignInWords::Flow => "Inloggen",
        SignInWords::Welcome => "Welkom bij Enterprise Demo",
        SignInWords::WelcomeBody => {
            "Log in bij de instantie van je organisatie om een beheerde sessie te starten."
        },
        SignInWords::Begin => "Aan de slag",
        SignInWords::Instance => "Je instantie",
        SignInWords::Address => "Adres van de instantie",
        SignInWords::AddressHelp => "Het adres dat je beheerder je heeft gegeven.",
        SignInWords::Known => "Gebruikt op dit apparaat",
        SignInWords::Continue => "Doorgaan",
        SignInWords::Checking => "Instantie controleren",
        SignInWords::Browser => "Log in met je browser",
        SignInWords::OpenBrowser => "Browser openen",
        SignInWords::Waiting => "Wachten op de browser",
        SignInWords::WaitingBody => {
            "Rond het inloggen af op de pagina die is geopend. Dit venster gaat vanzelf verder."
        },
        SignInWords::Code => "Je code",
        SignInWords::CodeBody => {
            "Voer deze code in op de inlogpagina wanneer daarom wordt gevraagd."
        },
        SignInWords::Copy => "Code kopiëren",
        SignInWords::Back => "Terug",
        SignInWords::Success => "Ingelogd",
        SignInWords::OpenApp => "Enterprise Demo openen",
        SignInWords::Retry => "Opnieuw proberen",
        SignInWords::Other => "Een andere instantie gebruiken",
        SignInWords::BrowserBody => {
            "{{instance}} logt je in op een pagina in je browser, zodat je wachtwoord nooit via deze app gaat."
        },
        SignInWords::SuccessBody => {
            "Je bent ingelogd bij {{instance}}. Het beleid daarvan geldt nu voor elke sessie hier."
        },
        SignInWords::AddressEmpty => "Voer een adres in, zoals acme.systemprompt.io.",
        SignInWords::AddressNotAnInstance => {
            "Op dit adres antwoordt geen instantie. Controleer de spelling of vraag het adres aan je beheerder."
        },
        SignInWords::UnreachableTitle => "Instantie onbereikbaar",
        SignInWords::UnreachableCause => "{{address}} gaf geen antwoord",
        SignInWords::UnreachableNext => {
            "Controleer het adres en je verbinding en probeer het opnieuw."
        },
        SignInWords::RefusedTitle => "Inloggen geweigerd",
        SignInWords::RefusedCause => "De instantie heeft deze inlogpoging niet geaccepteerd",
        SignInWords::RefusedNext => {
            "Probeer het opnieuw of vraag je beheerder je account te controleren."
        },
        SignInWords::ExpiredTitle => "Code verlopen",
        SignInWords::ExpiredCause => "Het inloggen duurde langer dan de code geldig is",
        SignInWords::ExpiredNext => "Probeer het opnieuw voor een nieuwe code.",
        SignInWords::OfflineTitle => "Offline",
        SignInWords::OfflineCause => "Dit apparaat heeft geen verbinding",
        SignInWords::OfflineNext => {
            "Maak verbinding met een netwerk; het inloggen gaat verder zodra je het opnieuw probeert."
        },
        SignInWords::IncompatibleTitle => "Update nodig",
        SignInWords::IncompatibleCause => "Deze app is ouder dan de instantie ondersteunt",
        SignInWords::IncompatibleNext => {
            "Installeer de nieuwste versie van deze app en log daarna in."
        },
        SignInWords::RateLimitedTitle => "Te veel pogingen",
        SignInWords::RateLimitedCause => "De instantie vroeg dit apparaat te wachten",
        SignInWords::RateLimitedNext => "Wacht een minuut en probeer het opnieuw.",
        SignInWords::InsecureTitle => "Geen veilige plek om de inloggegevens te bewaren",
        SignInWords::InsecureCause => {
            "De beveiligde opslag van dit apparaat (de sleutelhanger van het systeem) is vergrendeld of niet beschikbaar"
        },
        SignInWords::InsecureNext => {
            "Ontgrendel of activeer de sleutelhanger van het systeem en probeer het opnieuw."
        },
        SignInWords::NoHostTitle => "Hier geen inloggen voor de desktop",
        SignInWords::NoHostCause => "Deze instantie biedt de desktopapp niet aan",
        SignInWords::NoHostNext => {
            "Voer het adres in van een instantie die dat wel doet, of vraag je beheerder om het in te schakelen."
        },
        SignInWords::NotEnabledTitle => "Niet voor jou ingeschakeld",
        SignInWords::NotEnabledCause => {
            "Deze instantie heeft de desktopapp niet ingeschakeld voor je account"
        },
        SignInWords::NotEnabledNext => {
            "Vraag je beheerder om het voor je in te schakelen en probeer het opnieuw."
        },
        SignInWords::UnexpectedTitle => "Inloggen gestopt",
        SignInWords::UnexpectedCause => {
            "De inloggegevens konden niet op dit apparaat worden bewaard"
        },
        SignInWords::UnexpectedNext => {
            "Probeer het opnieuw; stopt het weer, vraag het dan aan je beheerder."
        },
        SignInWords::CleartextTitle => "Onversleuteld adres geweigerd",
        SignInWords::CleartextCause => {
            "{{address}} is een gewoon http-adres, waar deze app geen inloggegevens naartoe stuurt"
        },
        SignInWords::CleartextNext => "Voer het https-adres van de instantie in.",
        SignInWords::CertificateTitle => "Certificaat geweigerd",
        SignInWords::CertificateCause => {
            "{{address}} toonde een certificaat dat dit apparaat niet vertrouwt"
        },
        SignInWords::CertificateNext => {
            "Controleer het adres of vraag je beheerder naar het certificaat van de instantie."
        },
        SignInWords::UpdateFailedTitle => "Update gestopt",
        SignInWords::UpdateFailedNext => "Stopt het weer, vraag de update dan aan je beheerder.",
        SignInWords::Fact => "{{label}}: {{value}}",
        SignInWords::Sentence => "{{cause}}.",
        SignInWords::CauseAndNext => "{{cause}}. {{next}}",
        SignInWords::Update => "Update ophalen",
        SignInWords::UpdateTitle => "Werk deze app bij om in te loggen",
        SignInWords::Updating => "Deze app wordt bijgewerkt",
        SignInWords::ThisApp => "Deze app",
        SignInWords::InstanceAccepts => "Instantie accepteert",
        SignInWords::CheckAgain => "Opnieuw controleren",
        SignInWords::AskAdmin => "Vraag de update aan je beheerder.",
        SignInWords::UpdatingFetching => {
            "De update wordt van je instantie opgehaald. De app start vanzelf opnieuw."
        },
        SignInWords::UpdatingPercent => {
            "De update wordt gedownload en gecontroleerd ({{percent}}%). De app start vanzelf opnieuw."
        },
        SignInWords::OrLater => "{{floor}} of later",
        SignInWords::PitchHead => "Eén AI-systeem, overal waar je werkt.",
        SignInWords::PitchIntegrated => {
            "Geïntegreerd. Eén keer inloggen en één beleid op desktop, telefoon, web en terminal."
        },
        SignInWords::PitchPersonal => "Persoonlijk. Jouw modellen, jouw vaardigheden, jouw agents.",
        SignInWords::PitchSecure => "Veilig. Gecontroleerd voordat het draait, vastgelegd erna.",
        SignInWords::BrandFoot => {
            "Enterprise Demo {{version}} · Demoversie, in licentie gegeven door systemprompt.io"
        },
        SignInWords::Cancel => "Annuleren",
        SignInWords::DeniedTitle => "Aanmelding geweigerd",
        SignInWords::DeniedCause => "De aanmelding is in de browser geweigerd",
        SignInWords::DeniedNext => {
            "Probeer het opnieuw en accepteer de aanmelding op de pagina die opent."
        },
        SignInWords::AccountsTitle => "Accounts niet geladen",
        SignInWords::AccountsCause => "Deze app kon de accounts op dit apparaat niet laden",
        SignInWords::AccountsNext => "Probeer het opnieuw.",
        SignInWords::Choose => "Kies een instantie",
        SignInWords::ChooseBody => {
            "Kies de instantie waarmee deze werkruimte werkt. Je kunt er later meer toevoegen in Instellingen."
        },
        SignInWords::ChooseList => "Instantie",
        SignInWords::Finish => "Voltooien",
        SignInWords::Finalizing => "Configuratie voltooien",
        SignInWords::FinalizingBody => "Je skills en agents synchroniseren ({{synced}}/{{total}})",
        SignInWords::SkillsOne => "{{count}} skill",
        SignInWords::SkillsOther => "{{count}} skills",
        SignInWords::AgentsOne => "{{count}} agent",
        SignInWords::AgentsOther => "{{count}} agents",
        SignInWords::ServersOne => "{{count}} MCP-server",
        SignInWords::ServersOther => "{{count}} MCP-servers",
        SignInWords::Counts => "{{skills}} · {{agents}} · {{servers}}",
    }
}
