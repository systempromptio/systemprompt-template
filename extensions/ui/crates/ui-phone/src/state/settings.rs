//! What the shared Settings pages keep on the phone between frames: the rule
//! draft, the search text and the save book the shared views read.
//!
//! Which page is open is the route stack's, as for every pushed page.

use systemprompt_ui_components::theme::rune::TextEdit;
use systemprompt_ui_views::settings::{RuleDraft, SaveBook};

#[derive(Debug, Default)]
pub struct SettingsPage {
    pub draft: RuleDraft,
    pub search: TextEdit,
    pub saves: SaveBook,
}
