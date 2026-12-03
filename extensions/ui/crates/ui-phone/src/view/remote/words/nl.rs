//! The remote pages' words in Dutch.

use super::PhoneRemoteWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: PhoneRemoteWords) -> &'static str {
    match key {
        PhoneRemoteWords::Title => "Bediening op afstand",
        PhoneRemoteWords::PairTitle => "Een computer koppelen",
        PhoneRemoteWords::PairLead => {
            "Open op de computer Bediening op afstand en kies Een telefoon koppelen. Scan de code die verschijnt, of plak hem hier."
        },
        PhoneRemoteWords::Scan => "De code scannen",
        PhoneRemoteWords::CodeLabel => "Koppelcode",
        PhoneRemoteWords::CodePlaceholder => "Plak de code van de computer",
        PhoneRemoteWords::ReadCode => "Deze code gebruiken",
        PhoneRemoteWords::Reading => "De code wordt gelezen",
        PhoneRemoteWords::ConfirmTitle => "Is dit jouw computer?",
        PhoneRemoteWords::ConfirmLead => {
            "Controleer of de computer dezelfde sleutel toont voordat je koppelt. De code werkt één keer en verloopt om {{time}}."
        },
        PhoneRemoteWords::Instance => "Instantie: {{instance}}",
        PhoneRemoteWords::Fingerprint => "Sleutel van de computer: {{fingerprint}}",
        PhoneRemoteWords::NameLabel => "Naam van deze telefoon",
        PhoneRemoteWords::NamePlaceholder => "Mijn telefoon",
        PhoneRemoteWords::Pair => "Koppelen",
        PhoneRemoteWords::Cancel => "Annuleren",
        PhoneRemoteWords::Pairing => "Bezig met koppelen",
        PhoneRemoteWords::FailedTitle => "Koppelen is mislukt",
        PhoneRemoteWords::Expired => "Deze code is verlopen. Maak een nieuwe op de computer.",
        PhoneRemoteWords::AlreadyUsed => {
            "Deze code is al gebruikt. Maak een nieuwe op de computer."
        },
        PhoneRemoteWords::WrongInstance => {
            "Deze code is voor {{found}}, maar deze telefoon is aangemeld bij {{expected}}."
        },
        PhoneRemoteWords::RelayUnreachable => {
            "De relay van de instantie is onbereikbaar. Controleer de verbinding en probeer het opnieuw."
        },
        PhoneRemoteWords::Unreadable => "Dit is geen koppelcode.",
        PhoneRemoteWords::CameraDenied => {
            "De camera is niet toegestaan. Typ de code, of sta de camera toe in de instellingen van de telefoon."
        },
        PhoneRemoteWords::TryAgain => "Opnieuw proberen",
        PhoneRemoteWords::Desktops => "Gekoppelde computers",
        PhoneRemoteWords::NoDesktops => "Er is nog geen computer aan deze telefoon gekoppeld.",
        PhoneRemoteWords::Online => "Verbonden",
        PhoneRemoteWords::NotOnline => "Niet verbonden",
        PhoneRemoteWords::LastSeen => "Laatst gezien {{time}}",
        PhoneRemoteWords::Rename => "Naam wijzigen",
        PhoneRemoteWords::RenameLabel => "Naam van de computer",
        PhoneRemoteWords::Save => "Opslaan",
        PhoneRemoteWords::Unpair => "Ontkoppelen",
        PhoneRemoteWords::UnpairTitle => "{{name}} ontkoppelen?",
        PhoneRemoteWords::UnpairLead => {
            "De computer wordt meteen losgekoppeld en deze telefoon moet opnieuw gekoppeld worden om hem te bereiken."
        },
        PhoneRemoteWords::Keep => "Behouden",
        PhoneRemoteWords::Loading => "Laden",
        PhoneRemoteWords::Offline => "Deze telefoon is offline.",
        PhoneRemoteWords::Refused => "De instantie weigerde bediening op afstand.",
        PhoneRemoteWords::LoadFailed => "Laden mislukt: {{why}}",
        PhoneRemoteWords::Retry => "Opnieuw",
        PhoneRemoteWords::Back => "Terug",
        PhoneRemoteWords::Sessions => "Sessies",
        PhoneRemoteWords::NoSessions => "Nog geen sessies op deze computer.",
        PhoneRemoteWords::Connecting => "Verbinden met {{name}}",
        PhoneRemoteWords::Reconnecting => "Opnieuw verbinden met {{name}}, poging {{attempt}}",
        PhoneRemoteWords::LinkOffline => {
            "{{name}} is niet verbonden. Wat je ziet is mogelijk verouderd."
        },
        PhoneRemoteWords::Gone => {
            "{{name}} is weg. Hij slaapt misschien of heeft bediening op afstand uitgezet."
        },
        PhoneRemoteWords::Working => "Bezig",
        PhoneRemoteWords::NeedsYou => "Wacht op jou",
        PhoneRemoteWords::Done => "Klaar",
        PhoneRemoteWords::Error => "Fout",
        PhoneRemoteWords::Background => "{{count}} op de achtergrond",
        PhoneRemoteWords::Updated => "{{project}}, {{time}}",
        PhoneRemoteWords::You => "Jij: {{text}}",
        PhoneRemoteWords::Thinking => "Denkt na",
        PhoneRemoteWords::Thought => "{{seconds}} s nagedacht",
        PhoneRemoteWords::ThoughtPlain => "Gedachte",
        PhoneRemoteWords::Tools => "{{count}} toolaanroepen",
        PhoneRemoteWords::ToolsRunning => "{{count}} toolaanroepen, {{running}} bezig",
        PhoneRemoteWords::ToolsFailed => "{{count}} toolaanroepen, {{failed}} mislukt",
        PhoneRemoteWords::ToolLine => "{{name}}: {{label}}, {{status}}",
        PhoneRemoteWords::ToolRunning => "bezig",
        PhoneRemoteWords::ToolDone => "klaar",
        PhoneRemoteWords::ToolError => "mislukt",
        PhoneRemoteWords::Question => "De agent vraagt",
        PhoneRemoteWords::ReplyLabel => "Jouw antwoord",
        PhoneRemoteWords::ReplyPlaceholder => "Typ een antwoord",
        PhoneRemoteWords::Answer => "Antwoorden",
        PhoneRemoteWords::Dismiss => "Negeren",
        PhoneRemoteWords::Answered => "Beantwoord",
        PhoneRemoteWords::Permission => "Toestemming nodig: {{action}}",
        PhoneRemoteWords::Approve => "Goedkeuren",
        PhoneRemoteWords::Deny => "Weigeren",
        PhoneRemoteWords::Interrupted => "Gestopt",
        PhoneRemoteWords::TurnFailed => "Deze beurt is mislukt",
        PhoneRemoteWords::Composer => "Bericht aan de computer",
        PhoneRemoteWords::ComposerPlaceholder => "Vraag het de agent op de computer",
        PhoneRemoteWords::Stop => "Stoppen",
        PhoneRemoteWords::Opening => "De sessie wordt geopend",
        PhoneRemoteWords::Empty => "Nog niets in deze sessie.",
        PhoneRemoteWords::RenameUnoffered => {
            "De computer houdt de naam die hij koos. Hernoemen vanaf de telefoon kan nog niet."
        },
        PhoneRemoteWords::Revoked => {
            "{{name}} heeft deze telefoon ontkoppeld. Koppel opnieuw met een nieuwe code."
        },
        PhoneRemoteWords::KeyChanged => {
            "{{name}} antwoordde met een andere sleutel. Koppel opnieuw met een nieuwe code om die te vertrouwen."
        },
        PhoneRemoteWords::NotPaired => {
            "Er is geen computer gekoppeld, dus de telefoon kon dat niet versturen."
        },
        PhoneRemoteWords::DesktopRefused => {
            "De computer weigerde dat. De sessie is misschien al verder."
        },
        PhoneRemoteWords::LinkFailed => {
            "De verbinding met de computer viel weg voordat die antwoordde."
        },
        PhoneRemoteWords::PairAgain => "Opnieuw koppelen",
        PhoneRemoteWords::Unknown => "Iets wat de telefoon niet kan tonen: {{label}}",
    }
}
