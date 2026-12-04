//! The Home page's words in English.

use super::HomeWords;

#[must_use]
pub(super) const fn text(key: HomeWords) -> &'static str {
    match key {
        HomeWords::HomePage => "Home",
        HomeWords::Search => "Search sessions",
        HomeWords::Projects => "Projects",
        HomeWords::Sessions => "Sessions",
        HomeWords::NoProject => "No folder chosen",
        HomeWords::AddProject => "Open a folder",
        HomeWords::NewSession => "New session",
        HomeWords::GoTo => "Go to",
        HomeWords::Description => "Your project and the sessions you have run in it.",
        HomeWords::Instance => "Instance",
        HomeWords::NoSessionsTitle => "No sessions yet",
        HomeWords::NoSessionsLine => {
            "Start a session to ask, plan or build in this project. It is listed here when it begins."
        },
    }
}
