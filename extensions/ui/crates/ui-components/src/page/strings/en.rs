//! The page scaffold's words in English.

use super::PageWords;

#[must_use]
pub(super) const fn text(key: PageWords) -> &'static str {
    match key {
        PageWords::Loading => "Loading",
        PageWords::Actions => "Page actions",
        PageWords::Toolbar => "Toolbar",
        PageWords::List => "List",
        PageWords::Detail => "Detail",
        PageWords::FailedNext => "Try again once the connection is back.",
        PageWords::Refused => "Not permitted",
        PageWords::RefusedNext => "Ask an administrator for access.",
    }
}
