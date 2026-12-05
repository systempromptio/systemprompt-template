//! A run's words in Dutch.

use super::RunWords;

#[must_use]
pub(super) const fn text(key: RunWords) -> &'static str {
    match key {
        RunWords::Running => "Bezig",
        RunWords::WaitingApproval => "Wacht op goedkeuring",
        RunWords::Idle => "Inactief",
        RunWords::Offline => "Offline",
        RunWords::Completed => "Voltooid",
        RunWords::Failed => "Mislukt",
        RunWords::Cancelled => "Geannuleerd",
        RunWords::Released => "Gepauzeerd tot je volgende bericht",
        RunWords::ModeLocal => "Lokaal",
        RunWords::ModeSandboxed => "Afgeschermd",
        RunWords::ModeRemote => "Op afstand",
        RunWords::Started => "Gestart",
        RunWords::Finished => "Afgerond",
        RunWords::Error => "Fout",
        RunWords::Step => "Stap",
        RunWords::Message => "Bericht",
        RunWords::Tool => "Tool",
        RunWords::State => "Status",
        RunWords::Event => "Gebeurtenis",
    }
}
