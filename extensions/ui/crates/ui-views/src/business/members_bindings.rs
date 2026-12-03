//! Every Members intent on a key or in the command palette, in the table
//! shape the transcript's uses.

use systemprompt_ui_components::locale::Locale;

use super::MembersIntent;
use super::strings::{BizWords as W, word};
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for MembersIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn members_bindings_in(locale: Locale) -> Vec<Binding<MembersIntent>> {
    let say = |key: W| word(locale, key);
    vec![
        chord(MembersIntent::Refresh, "Mod+R"),
        palette(MembersIntent::Refresh, say(W::Refresh)),
        palette(MembersIntent::Retry, say(W::Retry)),
        palette(MembersIntent::Message, say(W::CmdMessageFirst)),
        palette(MembersIntent::ToggleSelect, say(W::CmdToggleFirst)),
        chord(MembersIntent::ClearSelection, "Escape"),
        palette(MembersIntent::ClearSelection, say(W::ClearSelection)),
        chord(MembersIntent::CreateGroup, "Mod+Enter"),
        palette(MembersIntent::CreateGroup, say(W::StartGroup)),
    ]
}
