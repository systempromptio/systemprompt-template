//! The page scaffold's words in Dutch.

use super::PageWords;

#[must_use]
pub(super) const fn text(key: PageWords) -> &'static str {
    match key {
        PageWords::Loading => "Laden",
        PageWords::Actions => "Pagina-acties",
        PageWords::Toolbar => "Werkbalk",
        PageWords::List => "Lijst",
        PageWords::Detail => "Details",
        PageWords::FailedNext => "Probeer het opnieuw zodra de verbinding terug is.",
        PageWords::Refused => "Niet toegestaan",
        PageWords::RefusedNext => "Vraag een beheerder om toegang.",
    }
}
