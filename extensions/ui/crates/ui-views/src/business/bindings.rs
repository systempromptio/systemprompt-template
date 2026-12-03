//! Every Messages intent in the command palette, in the table shape the
//! transcript's uses. An intent on one conversation or attachment takes the
//! first one listed.

use systemprompt_ui_components::locale::Locale;

use super::MessagesIntent;
use super::strings::{BizWords as W, word};
use crate::transcript::{Binding, IntoMake, Make, palette};

impl IntoMake<Self> for MessagesIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn messages_bindings_in(locale: Locale) -> Vec<Binding<MessagesIntent>> {
    let say = |key: W| word(locale, key);
    vec![
        palette(MessagesIntent::Refresh, say(W::Refresh)),
        palette(MessagesIntent::open, say(W::CmdOpen)),
        palette(MessagesIntent::CloseThread, say(W::BackToConversations)),
        palette(MessagesIntent::Send, say(W::Send)),
        palette(MessagesIntent::AttachOpenDocument, say(W::AttachOpen)),
        palette(
            MessagesIntent::remove_attachment,
            say(W::CmdRemoveAttachment),
        ),
        palette(MessagesIntent::Retry, say(W::Retry)),
        palette(MessagesIntent::ToggleEarlier, say(W::CmdToggleEarlier)),
    ]
}
