//! The shell's words in Dutch.

use super::ShellWords;

#[must_use]
pub(super) const fn text(key: ShellWords) -> &'static str {
    match key {
        ShellWords::NewChat => "Nieuwe chat",
        ShellWords::ChatNotOffered => "Chat wordt op deze instantie niet aangeboden.",
        ShellWords::NoAgent => "Er is nog geen agent om mee te praten.",
        ShellWords::Message => "Bericht",
        ShellWords::Ask => "Vraag maar raak",
        ShellWords::Listening => "Luistert",
        ShellWords::Search => "Zoeken",
        ShellWords::SearchSessions => "Sessies zoeken",
        ShellWords::Sessions => "Sessies",
        ShellWords::Today => "Vandaag",
        ShellWords::Yesterday => "Gisteren",
        ShellWords::Earlier => "Eerder",
        ShellWords::Recent => "Recent",
        ShellWords::NoSessions => "Nog geen sessies.",
        ShellWords::NoMatches => "Geen sessie komt overeen.",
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
    }
}
