//! The words in English.

use super::DashboardWords;

#[must_use]
pub(super) const fn text(key: DashboardWords) -> &'static str {
    match key {
        DashboardWords::Label => "Dashboard",
    }
}
