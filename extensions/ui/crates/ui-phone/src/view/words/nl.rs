//! The shell's words in Dutch.

use super::ShellWords;

#[must_use]
pub(super) const fn text(key: ShellWords) -> &'static str {
    match key {
        ShellWords::NewChat => "Nieuwe chat",
        ShellWords::ChatNotOffered => "Chat wordt op deze instantie niet aangeboden.",
        ShellWords::NoAgent => "Er is nog geen agent om mee te praten.",
        ShellWords::Listening => "Luistert",
        ShellWords::Search => "Zoeken",
        ShellWords::SearchSessions => "Sessies zoeken",
        ShellWords::Sessions => "Sessies",
        ShellWords::Recent => "Recent",
        ShellWords::Sections => "Onderdelen",
        ShellWords::Settings => "Instellingen",
        ShellWords::SignedIn => "Aangemeld",
        ShellWords::Synced => "Gesynchroniseerd",
        ShellWords::Reconnecting => "Opnieuw verbinden",
        ShellWords::Offline => "Offline",
        ShellWords::NotSynced => "Niet gesynchroniseerd",
        ShellWords::Hello => "Hallo",
        ShellWords::Starting => "Starten",
        ShellWords::NeedsYou => "Wacht op jou",
        ShellWords::Waiting => "{{count}} wachten",
        ShellWords::Notices => "Meldingen",
        ShellWords::Inbox => "Inbox",
        ShellWords::Notification => "Melding",
        ShellWords::Request => "Verzoek",
        ShellWords::Approvals => "Goedkeuringen",
        ShellWords::Runs => "Runs",
        ShellWords::Schedules => "Planningen",
        ShellWords::Governance => "Governance",
        ShellWords::Documents => "Documenten",
        ShellWords::Remote => "Op afstand",
        ShellWords::SignIn => "Aanmelden",
        ShellWords::Home => "Start",
        ShellWords::StartRun => "Een run starten",
        ShellWords::Run => "Run",
        ShellWords::Back => "Terug",
        ShellWords::OpenNavigation => "Navigatie openen",
        ShellWords::LabelWaiting => "{{label}}, {{count}} wachtend",
    }
}
