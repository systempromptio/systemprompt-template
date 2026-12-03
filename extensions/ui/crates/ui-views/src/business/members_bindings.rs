//! Every Members intent in the command palette, in the table shape the
//! transcript's uses. An intent on one member takes the first one listed.

use systemprompt_ui_components::locale::Locale;

use super::MembersIntent;
use super::strings::{BizWords as W, word};
use crate::transcript::{Binding, IntoMake, Make, palette};

impl IntoMake<Self> for MembersIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn members_bindings_in(locale: Locale) -> Vec<Binding<MembersIntent>> {
    let say = |key: W| word(locale, key);
    vec![
        palette(MembersIntent::Refresh, say(W::Refresh)),
        palette(MembersIntent::Retry, say(W::Retry)),
        palette(MembersIntent::Search, say(W::SearchMembers)),
        palette(MembersIntent::LoadMore, say(W::LoadMore)),
        palette(MembersIntent::message, say(W::CmdMessageFirst)),
        palette(MembersIntent::toggle_select, say(W::CmdToggleFirst)),
        palette(MembersIntent::ClearSelection, say(W::ClearSelection)),
        palette(MembersIntent::CreateGroup, say(W::StartGroup)),
    ]
}
