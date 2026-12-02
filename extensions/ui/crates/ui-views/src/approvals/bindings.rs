//! Every approvals intent in the command palette, in the table shape the
//! transcript's uses. Opening a request takes the focused row.

use super::ApprovalsIntent;
use crate::transcript::{Binding, IntoMake, Make, palette};

impl IntoMake<Self> for ApprovalsIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn approvals_bindings() -> Vec<Binding<ApprovalsIntent>> {
    vec![
        palette(ApprovalsIntent::Open, "Open this request"),
        palette(ApprovalsIntent::Refresh, "Reload the approvals"),
    ]
}
