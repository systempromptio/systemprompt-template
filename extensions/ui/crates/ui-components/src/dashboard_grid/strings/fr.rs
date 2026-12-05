//! The words in French.

use super::DashboardWords;

#[must_use]
pub(super) const fn text(key: DashboardWords) -> &'static str {
    match key {
        DashboardWords::Label => "Tableau de bord",
    }
}
