//! The Home page's words in Dutch.

use super::HomeWords;

#[must_use]
pub(super) const fn text(key: HomeWords) -> &'static str {
    match key {
        HomeWords::HomePage => "Start",
        HomeWords::Search => "Sessies zoeken",
        HomeWords::Projects => "Projecten",
        HomeWords::Sessions => "Sessies",
        HomeWords::NoProject => "Geen map gekozen",
        HomeWords::AddProject => "Een map openen",
        HomeWords::NewSession => "Nieuwe sessie",
        HomeWords::GoTo => "Ga naar",
        HomeWords::Description => "Je project en de sessies die je erin hebt gevoerd.",
        HomeWords::Instance => "Instantie",
        HomeWords::NoSessionsTitle => "Nog geen sessies",
        HomeWords::NoSessionsLine => {
            "Start een sessie om in dit project te vragen, te plannen of te bouwen. Ze verschijnt hier zodra ze begint."
        },
    }
}
