//! Every Messages intent on a key or in the command palette, in the table
//! shape the transcript's uses.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::reference::Reference;

use super::messages_thread::problem_word;
use super::strings::{BizWords as W, say, word};
use super::{MessageProblem, MessagesIntent};
use crate::transcript::{Binding, IntoMake, Make, RowRef, chord, palette};

impl IntoMake<Self> for MessagesIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

impl MessagesIntent {
    #[must_use]
    pub fn open_reference(row: RowRef) -> Self {
        Self::OpenReference(Reference::Group(row.0))
    }
}

#[must_use]
pub fn share_to_in(locale: Locale, name: &str) -> String {
    say(locale, W::ShareTo, &[("name", name)])
}

#[must_use]
pub fn message_problem_in(locale: Locale, problem: MessageProblem) -> &'static str {
    word(locale, problem_word(problem))
}

#[must_use]
pub fn day_in(locale: Locale, days_ago: i64, date: &str) -> String {
    match days_ago {
        0 => word(locale, W::Today).to_owned(),
        1 => word(locale, W::Yesterday).to_owned(),
        _ => date.to_owned(),
    }
}

#[must_use]
pub fn messages_bindings() -> Vec<Binding<MessagesIntent>> {
    messages_bindings_in(Locale::En)
}

#[must_use]
pub fn messages_bindings_in(locale: Locale) -> Vec<Binding<MessagesIntent>> {
    let say = |key: W| word(locale, key);
    vec![
        chord(MessagesIntent::Refresh, "Mod+R"),
        palette(MessagesIntent::Refresh, say(W::Refresh)),
        chord(MessagesIntent::Send, "Mod+Enter"),
        palette(MessagesIntent::Send, say(W::Send)),
        chord(MessagesIntent::NewGroup, "Mod+Alt+N"),
        palette(MessagesIntent::NewGroup, say(W::NewGroup)),
        chord(MessagesIntent::Browse, "Mod+Alt+B"),
        palette(MessagesIntent::Browse, say(W::BrowseGroups)),
        chord(MessagesIntent::Open, "Enter"),
        palette(MessagesIntent::Open, say(W::Conversations)),
        palette(MessagesIntent::CloseThread, say(W::CloseThread)),
        palette(MessagesIntent::CloseBrowse, say(W::CloseBrowse)),
        palette(MessagesIntent::AttachOpenDocument, say(W::AttachOpen)),
        chord(MessagesIntent::RemoveAttachment, "Mod+Backspace"),
        palette(MessagesIntent::Retry, say(W::Retry)),
        palette(MessagesIntent::StartDm, say(W::StartDirectMessage)),
        palette(MessagesIntent::SetVisibility(true), say(W::Public)),
        palette(MessagesIntent::SetVisibility(false), say(W::Private)),
        palette(MessagesIntent::SetAgentOnly(true), say(W::AgentOnly)),
        palette(MessagesIntent::ToggleInvite, say(W::Invite)),
        palette(MessagesIntent::CreateGroup, say(W::Create)),
        palette(MessagesIntent::CancelNew, say(W::Cancel)),
        palette(MessagesIntent::Join, say(W::Join)),
        palette(MessagesIntent::Leave, say(W::Leave)),
        palette(MessagesIntent::CancelLeave, say(W::Cancel)),
        palette(MessagesIntent::AddMember, say(W::AddMember)),
        palette(MessagesIntent::Continue, say(W::Continue)),
        palette(MessagesIntent::OpenCard, say(W::OpenSharedItem)),
        palette(MessagesIntent::open_reference, say(W::OpenGroupReference)),
        palette(MessagesIntent::LoadEarlier, say(W::LoadEarlier)),
    ]
}
