//! Every approvals intent in the command palette, in the table shape the
//! transcript's uses. Opening a request takes the focused row.

use systemprompt_ui_components::locale::Locale;

use super::ApprovalsIntent;
use super::strings::{ApprovalWords as W, word};
use crate::transcript::{Binding, IntoMake, Make, palette};

impl IntoMake<Self> for ApprovalsIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn approvals_bindings() -> Vec<Binding<ApprovalsIntent>> {
    approvals_bindings_in(Locale::En)
}

#[must_use]
pub fn approvals_bindings_in(locale: Locale) -> Vec<Binding<ApprovalsIntent>> {
    vec![
        palette(ApprovalsIntent::Open, word(locale, W::CmdOpen)),
        palette(ApprovalsIntent::Refresh, word(locale, W::CmdReload)),
    ]
}
