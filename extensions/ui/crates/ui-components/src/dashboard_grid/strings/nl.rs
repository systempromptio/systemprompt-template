//! The words in Dutch.

use super::DashboardWords;

#[must_use]
pub(super) const fn text(key: DashboardWords) -> &'static str {
    match key {
        DashboardWords::Label => "Dashboard",
    }
}
